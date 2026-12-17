//! Shell completion: the scripts alors ships, and the candidate lookup they
//! call back into (`alors --complete`).
//!
//! The scripts are deliberately dumb pipes. Rather than teaching each shell the
//! task model, a script collects the words typed so far and asks the binary
//! what fits next — so a new flag, or a task added to `tasks.alors` a second
//! ago, needs no regenerating of what the user already installed.
//!
//! The protocol: `alors --complete <words...>` prints one candidate per line
//! and exits 0 — offer those, and only those, even when there are none. Exit
//! status 1 says a file name goes here instead, and the script hands the word
//! to the shell's own file completion.

use crate::parser::Taskfile;

/// Every flag alors accepts, in help order. Offered only when the word being
/// completed starts with `-` in first position: flags are never task arguments.
const FLAGS: &[&str] = &[
    "--taskfile",
    "--help",
    "--help-ai",
    "--version",
    "--completion-script",
    "--complete",
];

/// The shells `--completion-script` can emit a script for.
pub const SHELLS: &[&str] = &["zsh", "bash"];

/// What `--completion-script` has for one shell.
pub struct Script {
    /// The script itself — everything stdout gets.
    pub text: &'static str,
    /// How to install it: the note that follows the script when it lands on a
    /// terminal rather than in a file, so that whoever is reading it isn't
    /// left guessing where it goes. Written for the same prompt the script
    /// just scrolled past, hence no heading of its own.
    pub install: &'static str,
}

/// The completion script for `shell`, or `None` if it isn't one we ship.
pub fn script(shell: &str) -> Option<Script> {
    match shell {
        "zsh" => Some(Script {
            text: include_str!("../completions/alors.zsh"),
            install: ZSH_INSTALL,
        }),
        "bash" => Some(Script {
            text: include_str!("../completions/alors.bash"),
            install: BASH_INSTALL,
        }),
        _ => None,
    }
}

const ZSH_INSTALL: &str = "\
That's the zsh completion script. It's a completion function, which zsh loads
by name from a directory on its $fpath — so save it there (don't paste it into
~/.zshrc):

    mkdir -p ~/.zfunc
    alors --completion-script zsh > ~/.zfunc/_alors

and make sure ~/.zshrc has, before `compinit` runs:

    fpath+=(~/.zfunc)
    autoload -Uz compinit && compinit

Then open a new shell (or `exec zsh`).";

const BASH_INSTALL: &str = "\
That's the bash completion script. Save it where the bash-completion package
looks for it:

    mkdir -p ~/.local/share/bash-completion/completions
    alors --completion-script bash > ~/.local/share/bash-completion/completions/alors

With bash-completion installed, that's all: it loads the script the first time
you complete `alors`. Without it, have ~/.bashrc load the script itself:

    source ~/.local/share/bash-completion/completions/alors

Then open a new shell (or `exec bash`).";

/// What fits the word under the cursor.
#[derive(Debug, PartialEq, Eq)]
pub enum Completion {
    /// These words and nothing else. Empty means nothing fits — and then
    /// nothing is offered, not the files in the directory: no word of an alors
    /// command line is a file name until a task is waiting for an argument.
    Words(Vec<String>),
    /// A file name may go here: the path after `--taskfile`, or an argument a
    /// task still has a parameter for. The shell's own file completion is
    /// better at those than we would be.
    Files,
}

/// What fits the word currently being completed.
///
/// `words` is everything typed after `alors`, the word under the cursor last —
/// empty when the cursor sits after a space. Offered words are already
/// filtered by that word, so a script can offer them verbatim.
///
/// `taskfile` is whichever file those words point at — the one in the current
/// directory, or the one named by a leading `--taskfile`, which the caller
/// resolves before calling.
pub fn candidates(taskfile: Option<&Taskfile>, words: &[String]) -> Completion {
    let (cur, typed) = match words.split_last() {
        Some((cur, typed)) => (cur.as_str(), typed),
        None => ("", &[] as &[String]),
    };

    // Flags only make sense in first position, and only once the user has
    // committed to one by typing `-`.
    if typed.is_empty() && cur.starts_with('-') {
        return Completion::Words(matching(FLAGS.iter().copied(), cur));
    }

    // `--taskfile` takes a path.
    if typed == ["--taskfile"] {
        return Completion::Files;
    }

    // Past that path, the words read as an ordinary task path — against the
    // file they point at, which the caller has already loaded for us.
    let typed = match typed {
        [flag, _path, rest @ ..] if flag == "--taskfile" => rest,
        _ => typed,
    };

    // `--completion-script` is the one flag that takes a value: the shell name.
    if typed.first().map(String::as_str) == Some("--completion-script") {
        return Completion::Words(if typed.len() == 1 {
            matching(SHELLS.iter().copied(), cur)
        } else {
            Vec::new()
        });
    }

    // Every other flag stands alone — nothing follows it.
    if typed.first().is_some_and(|w| w.starts_with('-')) {
        return Completion::Words(Vec::new());
    }

    // Outside a project there is no task to name.
    let Some(taskfile) = taskfile else {
        return Completion::Words(Vec::new());
    };

    // Otherwise the words typed so far are a task path, then that task's
    // arguments. Split them where the resolver does: descent is greedy, so
    // every word naming something directly under the path extends it.
    let mut depth = 0;
    while depth < typed.len() && taskfile.children(&typed[..depth]).contains(&typed[depth]) {
        depth += 1;
    }
    let (path, args) = typed.split_at(depth);

    // Right after the path, what sits directly under it: tasks and namespaces.
    if args.is_empty() {
        let under = matching(taskfile.children(path), cur);
        if !under.is_empty() {
            return Completion::Words(under);
        }
    }

    // Otherwise the word can only be an argument — if the path is a task with
    // a parameter still to fill. An argument can be anything; a file name is
    // the best guess.
    match taskfile.get(path) {
        Some(task) if args.len() < task.params.len() => Completion::Files,
        _ => Completion::Words(Vec::new()),
    }
}

fn matching<I: IntoIterator<Item = S>, S: AsRef<str>>(items: I, prefix: &str) -> Vec<String> {
    items
        .into_iter()
        .filter(|item| item.as_ref().starts_with(prefix))
        .map(|item| item.as_ref().to_string())
        .collect()
}
