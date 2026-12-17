#[path = "../src/complete.rs"]
mod complete;
#[path = "../src/parser.rs"]
mod parser;

use complete::{candidates, script, Completion, SHELLS};

const SAMPLE: &str = r#"
build:
    cmake --build

build::release:
    make --preset release

docker::build:
    docker build -t app .

docker::push:
    docker push app

greet name:
    echo hello {{name}}
"#;

fn vf(src: &str) -> parser::Taskfile {
    parser::parse(src).expect("parse ok")
}

/// The words a shell hands us: everything typed after `alors`, the word under
/// the cursor last (empty when the cursor sits after a space).
fn words(w: &[&str]) -> Vec<String> {
    w.iter().map(|s| s.to_string()).collect()
}

/// The words we'd offer. A test that expects file names says so with
/// `files_in` instead.
fn complete_in(src: &str, w: &[&str]) -> Vec<String> {
    match candidates(Some(&vf(src)), &words(w)) {
        Completion::Words(words) => words,
        Completion::Files => panic!("{:?} asks for file names, not words", w),
    }
}

/// Whether we'd hand these words to the shell's file completion.
fn files_in(src: &str, w: &[&str]) -> bool {
    candidates(Some(&vf(src)), &words(w)) == Completion::Files
}

#[test]
fn empty_word_offers_every_top_level_name() {
    // `docker` is a namespace with no task of its own — still a valid next word.
    assert_eq!(
        complete_in(SAMPLE, &[""]),
        vec!["build", "docker", "greet"]
    );
}

#[test]
fn no_words_at_all_is_the_same_as_an_empty_word() {
    assert_eq!(
        candidates(Some(&vf(SAMPLE)), &[]),
        Completion::Words(words(&["build", "docker", "greet"]))
    );
}

#[test]
fn candidates_are_filtered_by_the_word_being_typed() {
    assert_eq!(complete_in(SAMPLE, &["d"]), vec!["docker"]);
    assert_eq!(complete_in(SAMPLE, &["zzz"]), Vec::<String>::new());
}

#[test]
fn a_typed_namespace_offers_its_subtasks() {
    assert_eq!(complete_in(SAMPLE, &["docker", ""]), vec!["build", "push"]);
    assert_eq!(complete_in(SAMPLE, &["docker", "p"]), vec!["push"]);
    // `build` is both a task and a namespace.
    assert_eq!(complete_in(SAMPLE, &["build", ""]), vec!["release"]);
}

#[test]
fn a_task_argument_is_left_to_file_completion() {
    // `greet` still has a parameter to fill. An argument can be anything, and
    // a file name is the best guess.
    assert!(files_in(SAMPLE, &["greet", ""]));
    assert!(files_in(SAMPLE, &["greet", "RE"]));
}

#[test]
fn where_nothing_can_go_nothing_is_offered() {
    // Not even file names: none of these words can be one.
    // A first word that names no task.
    assert!(complete_in(SAMPLE, &["zzz"]).is_empty());
    // Past a word that names no task.
    assert!(complete_in(SAMPLE, &["nope", ""]).is_empty());
    // Past a task that takes no arguments.
    assert!(complete_in(SAMPLE, &["docker", "push", ""]).is_empty());
    // Past a task whose parameters are all filled.
    assert!(complete_in(SAMPLE, &["greet", "you", ""]).is_empty());
    // Under a namespace, a word that names nothing there.
    assert!(complete_in(SAMPLE, &["docker", "zzz", ""]).is_empty());
}

#[test]
fn a_task_that_is_also_a_namespace_offers_its_subtasks_first() {
    let src = "test suite:\n    echo {{suite}}\n\ntest::unit:\n    echo unit\n";
    assert_eq!(complete_in(src, &["test", ""]), vec!["unit"]);
    // A word that names no subtask can only be the task's argument.
    assert!(files_in(src, &["test", "Cargo"]));
}

#[test]
fn a_leading_dash_offers_flags() {
    assert_eq!(
        complete_in(SAMPLE, &["-"]),
        vec![
            "--taskfile",
            "--help",
            "--help-ai",
            "--version",
            "--completion-script",
            "--complete"
        ]
    );
    assert_eq!(complete_in(SAMPLE, &["--he"]), vec!["--help", "--help-ai"]);
    // Only in first position: a task never takes flags.
    assert!(complete_in(SAMPLE, &["docker", "-"]).is_empty());
}

#[test]
fn completion_script_flag_offers_its_shells() {
    assert_eq!(complete_in(SAMPLE, &["--completion-script", ""]), SHELLS.to_vec());
    assert_eq!(complete_in(SAMPLE, &["--completion-script", "z"]), vec!["zsh"]);
    assert_eq!(complete_in(SAMPLE, &["--completion-script", "b"]), vec!["bash"]);
    assert!(complete_in(SAMPLE, &["--completion-script", "zsh", ""]).is_empty());
}

#[test]
fn taskfile_hands_its_path_to_the_shell_then_completes_that_file() {
    // The path itself is the shell's to complete.
    assert!(files_in(SAMPLE, &["--taskfile", ""]));
    // Past the path, the words are an ordinary task path — against the file the
    // caller loaded on our behalf.
    assert_eq!(
        complete_in(SAMPLE, &["--taskfile", "other/f.alors", ""]),
        vec!["build", "docker", "greet"]
    );
    assert_eq!(
        complete_in(SAMPLE, &["--taskfile", "other/f.alors", "docker", ""]),
        vec!["build", "push"]
    );
}

#[test]
fn other_flags_stand_alone() {
    assert!(complete_in(SAMPLE, &["--version", ""]).is_empty());
    assert!(complete_in(SAMPLE, &["--help", "b"]).is_empty());
}

#[test]
fn without_a_taskfile_only_flags_complete() {
    // Outside a project <TAB> must stay quiet rather than error — and quiet
    // means no file names either: there is no task to take them.
    assert_eq!(candidates(None, &words(&[""])), Completion::Words(vec![]));
    assert_eq!(candidates(None, &words(&["docker", ""])), Completion::Words(vec![]));
    assert_eq!(
        candidates(None, &words(&["--v"])),
        Completion::Words(words(&["--version"]))
    );
    // Except the path `--taskfile` takes: that's how you point at a project.
    assert_eq!(candidates(None, &words(&["--taskfile", ""])), Completion::Files);
}

#[test]
fn every_supported_shell_ships_a_script() {
    for shell in SHELLS {
        let script = script(shell).unwrap_or_else(|| panic!("no script for {}", shell));
        // Each script must actually speak the protocol it is half of.
        assert!(script.text.contains("alors --complete"), "{} script is out of date", shell);
        // And its install note must name the command that produces it, so
        // the reader can follow it verbatim.
        assert!(
            script.install.contains(&format!("alors --completion-script {} >", shell)),
            "{} install note doesn't say how to save the script",
            shell
        );
    }
    assert!(script("fish").is_none());
}
