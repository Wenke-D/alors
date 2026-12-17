//! End-to-end tests: these spawn the real binary, where every other test file
//! drives the modules directly. What only shows up here is the wiring — flag
//! parsing, exit codes, which directory a body actually runs in.
//!
//! `--taskfile` is what makes them cheap: one fixtures directory can hold many
//! taskfiles side by side, instead of one directory per case.

use std::path::Path;
use std::process::{Command, Output};

const FIXTURE: &str = "tests/fixtures/basic.alors";

/// Run the binary from the crate root, the way a user standing in the project
/// would.
fn alors(args: &[&str]) -> Output {
    alors_in(env!("CARGO_MANIFEST_DIR"), args)
}

/// Run it from somewhere else — for the cases that are *about* the directory.
fn alors_in(dir: impl AsRef<Path>, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_alors"))
        .args(args)
        .current_dir(dir)
        .output()
        .expect("the alors binary runs")
}

fn stdout(out: &Output) -> String {
    String::from_utf8(out.stdout.clone()).expect("stdout is utf-8")
}

fn stderr(out: &Output) -> String {
    String::from_utf8(out.stderr.clone()).expect("stderr is utf-8")
}

fn code(out: &Output) -> i32 {
    out.status.code().expect("the process exited normally")
}

#[test]
fn a_body_runs_beside_its_own_taskfile() {
    // The whole point of --taskfile: `alors --taskfile X` is `cd $(dirname X)`,
    // so a body's relative paths mean what they mean in *its* project.
    let out = alors(&["--taskfile", FIXTURE, "where"]);
    assert_eq!(code(&out), 0, "{}", stderr(&out));
    assert!(
        Path::new(stdout(&out).trim()).ends_with("tests/fixtures"),
        "body ran in {:?}, not the fixture's directory",
        stdout(&out).trim()
    );
}

#[test]
fn a_pointed_at_taskfile_runs_tasks_normally() {
    let out = alors(&["--taskfile", FIXTURE, "greet", "world"]);
    assert_eq!(code(&out), 0, "{}", stderr(&out));
    assert_eq!(stdout(&out).trim(), "hello world");

    let out = alors(&["--taskfile", FIXTURE, "ns", "sub"]);
    assert_eq!(stdout(&out).trim(), "in the namespace");

    // The bare namespace falls back to its same-named default task.
    let out = alors(&["--taskfile", FIXTURE, "ns"]);
    assert_eq!(stdout(&out).trim(), "the namespace default");
}

#[test]
fn a_flag_after_the_task_name_is_one_of_its_arguments() {
    // Flags are recognized before the task only. Past it the resolver's rule
    // holds: remaining tokens are arguments, whatever they look like.
    let out = alors(&["--taskfile", FIXTURE, "greet", "--taskfile"]);
    assert_eq!(code(&out), 0, "{}", stderr(&out));
    assert_eq!(stdout(&out).trim(), "hello --taskfile");
}

#[test]
fn a_missing_taskfile_names_the_path_that_was_asked_for() {
    let out = alors(&["--taskfile", "nope.alors", "where"]);
    assert_eq!(code(&out), 2);
    assert!(stderr(&out).contains("no taskfile at `nope.alors`"), "{}", stderr(&out));
}

#[test]
fn taskfile_without_a_path_is_an_error() {
    let out = alors(&["--taskfile"]);
    assert_eq!(code(&out), 2);
    assert!(stderr(&out).contains("needs a path"), "{}", stderr(&out));
}

#[test]
fn a_directory_without_a_taskfile_points_at_help() {
    // tests/fixtures holds taskfiles, but nothing named `tasks.alors`.
    let out = alors_in("tests/fixtures", &[]);
    assert_eq!(code(&out), 2);
    assert!(stderr(&out).contains("no `tasks.alors`"), "{}", stderr(&out));
    assert!(stderr(&out).contains("--help"), "{}", stderr(&out));
}

#[test]
fn help_and_version_work_without_any_taskfile() {
    let out = alors_in("tests/fixtures", &["--help"]);
    assert_eq!(code(&out), 0);
    assert!(stdout(&out).contains("Usage:"));

    let out = alors_in("tests/fixtures", &["--version"]);
    assert_eq!(code(&out), 0);
    assert_eq!(stdout(&out).trim(), format!("alors {}", env!("CARGO_PKG_VERSION")));
}

#[test]
fn ai_help_prints_the_same_guide_with_or_without_a_project() {
    for dir in [".", "tests/fixtures"] {
        let out = alors_in(dir, &["--help-ai"]);
        assert_eq!(code(&out), 0, "{}", stderr(&out));
        assert_eq!(stdout(&out), include_str!("../doc/help_ai.md"));
        assert_eq!(stderr(&out), "");
    }
}

#[test]
fn completion_reads_the_taskfile_it_is_pointed_at() {
    let out = alors(&["--complete", "--taskfile", FIXTURE, ""]);
    assert_eq!(code(&out), 0);
    let listed = stdout(&out);
    let names: Vec<&str> = listed.lines().map(str::trim).collect();
    assert_eq!(names, vec!["greet", "ns", "where"]);

    let out = alors(&["--complete", "--taskfile", FIXTURE, "ns", ""]);
    assert_eq!(stdout(&out).trim(), "sub");
}

#[test]
fn bare_alors_lists_the_tasks_then_points_at_help() {
    let out = alors(&["--taskfile", FIXTURE]);
    assert_eq!(code(&out), 0, "{}", stderr(&out));
    let listing = stdout(&out);
    assert!(listing.starts_with(&format!("Tasks in {}:\n", FIXTURE)), "{}", listing);
    assert!(listing.contains("\n  ns (+ subtasks)\n"), "{}", listing);
    assert!(listing.trim_end().ends_with("see `alors --help` for more."), "{}", listing);

    // `--help` is the more: its own listing doesn't send you back to it.
    let help = stdout(&alors(&["--taskfile", FIXTURE, "--help"]));
    assert!(help.contains(&format!("Tasks in {}:\n", FIXTURE)), "{}", help);
    assert!(!help.contains("see `alors --help`"), "{}", help);
}

#[test]
fn completion_stays_silent_and_successful_outside_a_project() {
    // A completion function must never spew into the prompt.
    let out = alors_in("tests/fixtures", &["--complete", ""]);
    assert_eq!(code(&out), 0);
    assert_eq!(stdout(&out), "");
    assert_eq!(stderr(&out), "");
}

#[test]
fn the_completion_script_is_printed_for_a_shell_we_ship() {
    let out = alors(&["--completion-script", "zsh"]);
    assert_eq!(code(&out), 0);
    assert!(stdout(&out).starts_with("#compdef alors"), "{}", stdout(&out));
    // Redirected (as here: stdout is a pipe), the script is all there is — the
    // file it's being saved into must stay clean, and the terminal quiet.
    assert_eq!(stderr(&out), "");

    let out = alors(&["--completion-script", "fish"]);
    assert_eq!(code(&out), 2);
    assert!(stderr(&out).contains("supported shells: zsh, bash"), "{}", stderr(&out));
}

/// PATH with the binary under test first, for a shell script that calls
/// `alors` by name.
#[cfg(unix)]
fn path_with_alors() -> String {
    let bin_dir = Path::new(env!("CARGO_BIN_EXE_alors")).parent().unwrap();
    format!("{}:{}", bin_dir.display(), std::env::var("PATH").unwrap_or_default())
}

/// What a completion script offers for `line`, cursor at its end: the words,
/// one each, or `<files>` when it leaves the word to the shell's own file
/// completion. Blank lines are dropped.
#[cfg(unix)]
fn offered(out: Output) -> Vec<String> {
    assert!(out.status.success(), "{}", stderr(&out));
    stdout(&out).lines().filter(|l| !l.is_empty()).map(String::from).collect()
}

/// Load the bash script into a real bash and run its completion function the
/// way bash would on <TAB>. An empty COMPREPLY means file names (`-o default`)
/// unless the script turned that off with compopt — which only works while
/// readline is completing, so a stand-in records it here.
#[cfg(unix)]
fn bash_completes(line: &str) -> Vec<String> {
    offered(
        Command::new("bash")
            .args([
                "--norc",
                "--noprofile",
                "-c",
                r#"eval "$(alors --completion-script bash)"
                   files=yes
                   compopt() { [[ $* == "+o default" ]] && files=; }
                   COMP_LINE=$1 COMP_POINT=${#1}
                   read -ra COMP_WORDS <<< "$1"
                   [[ $1 == *" " ]] && COMP_WORDS+=("")
                   COMP_CWORD=$(( ${#COMP_WORDS[@]} - 1 ))
                   _alors alors "${COMP_WORDS[COMP_CWORD]}" "${COMP_WORDS[COMP_CWORD-1]}"
                   printf '%s\n' "${COMPREPLY[@]}"
                   if (( ${#COMPREPLY[@]} == 0 )) && [[ $files ]]; then echo '<files>'; fi"#,
                "bash",
                line,
            ])
            .env("PATH", path_with_alors())
            .current_dir(env!("CARGO_MANIFEST_DIR"))
            .output()
            .expect("bash runs"),
    )
}

/// The same for zsh: run the script with `words` and CURRENT set the way the
/// completion system sets them, and compadd and _files — which only work
/// while zsh is completing — replaced by stand-ins that print what they get.
/// Like the real one, the compadd stand-in fails when it adds nothing.
#[cfg(unix)]
fn zsh_completes(line: &str) -> Vec<String> {
    offered(
        Command::new("zsh")
            .args([
                "-f",
                "-c",
                r#"compadd() { (( ${(P)#2} )) && print -rl -- "${(@P)2}" }
                   _files() { print -r -- '<files>' }
                   words=( ${(z)1} )
                   [[ $1 == *' ' ]] && words+=( '' )
                   CURRENT=${#words}
                   # Nothing added is a failed completion, not a failed run.
                   eval "$(alors --completion-script zsh)" || true"#,
                "zsh",
                line,
            ])
            .env("PATH", path_with_alors())
            .current_dir(env!("CARGO_MANIFEST_DIR"))
            .output()
            .expect("zsh runs"),
    )
}

#[cfg(unix)]
#[test]
fn the_scripts_offer_what_alors_says_fits() {
    let f = format!("alors --taskfile {}", FIXTURE);
    for completes in [bash_completes as fn(&str) -> Vec<String>, zsh_completes] {
        assert_eq!(completes(&format!("{} ", f)), vec!["greet", "ns", "where"]);
        assert_eq!(completes(&format!("{} g", f)), vec!["greet"]);
        assert_eq!(completes(&format!("{} ns ", f)), vec!["sub"]);
        assert_eq!(completes("alors --completion-script b"), vec!["bash"]);
        // A task's argument, or a path: those are the shell's to complete.
        assert_eq!(completes(&format!("{} greet ", f)), vec!["<files>"]);
        assert_eq!(completes("alors --taskfile "), vec!["<files>"]);
        // Where no file name can go, nothing — not the directory's files.
        assert!(completes(&format!("{} where ", f)).is_empty());
        assert!(completes("alors --version ").is_empty());
    }
}

/// Run the binary with a terminal on stdout, for what depends on whether a
/// person is looking. zsh's zpty module lends a pty and copies whatever the
/// child writes to it — stdout and stderr alike — to its own stdout. (`script`
/// would be the obvious tool, but the macOS one insists on a terminal on *its*
/// stdin, which `cargo test` doesn't have.)
#[cfg(unix)]
fn alors_on_a_terminal(args: &[&str]) -> String {
    let out = Command::new("zsh")
        .args(["-c", "zmodload zsh/zpty && zpty p \"$@\" && zpty -r p", "zpty"])
        .arg(env!("CARGO_BIN_EXE_alors"))
        .args(args)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("zsh lends us a pty");
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    // A pty turns every newline into \r\n.
    String::from_utf8_lossy(&out.stdout).replace("\r\n", "\n")
}

#[cfg(unix)]
#[test]
fn on_a_terminal_the_completion_script_comes_with_install_notes() {
    // Printed straight to the terminal, the script is being *read* — and what
    // the reader needs next is where to put it.
    let out = alors_on_a_terminal(&["--completion-script", "zsh"]);
    assert!(out.contains("#compdef alors"), "{}", out);
    assert!(out.contains("alors --completion-script zsh > ~/.zfunc/_alors"), "{}", out);
    assert!(out.contains("fpath+=(~/.zfunc)"), "{}", out);
}
