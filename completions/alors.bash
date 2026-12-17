# bash completion for alors — https://github.com/Wenke-D/alors
#
# Install it once, and have ~/.bashrc load it:
#     alors --completion-script bash > ~/.local/share/bash-completion/completions/alors
# with `source ~/.local/share/bash-completion/completions/alors` in ~/.bashrc
# (the bash-completion package, if you have it, finds it there on its own).

_alors() {
    # Hand alors every word typed so far, then the one under the cursor — only
    # up to the cursor, which is what bash passes as $2 (it may be empty) — and
    # let the binary itself decide what fits there.
    local out candidate
    COMPREPLY=()
    if ! out=$(command alors --complete \
        "${COMP_WORDS[@]:1:COMP_CWORD-1}" "$2" 2>/dev/null); then
        # alors says a file name goes here: a task's argument, or the path
        # after --taskfile. An empty COMPREPLY hands the word to bash's own
        # file completion (`-o default`).
        return 0
    fi
    # A loop rather than mapfile: macOS still ships bash 3.2.
    while IFS= read -r candidate; do
        [[ -n $candidate ]] && COMPREPLY+=("$candidate")
    done <<< "$out"
    # Exactly these, even when that's none: a task, a namespace or a flag is
    # never a file name. Turning the file fallback off for one completion takes
    # compopt, which bash 3.2 lacks — there, an empty list still lists files.
    if (( ${#COMPREPLY[@]} == 0 )); then
        compopt +o default 2>/dev/null
    fi
    return 0
}

complete -o default -F _alors alors
