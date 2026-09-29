# bash completion for alors — https://github.com/Wenke-D/alors
#
# Install it once, and have ~/.bashrc load it:
#     alors --completion-script bash > ~/.local/share/bash-completion/completions/alors
# with `source ~/.local/share/bash-completion/completions/alors` in ~/.bashrc
# (the bash-completion package, if you have it, finds it there on its own).

_alors() {
    # Hand alors every word typed so far, then the one under the cursor — only
    # up to the cursor, which is what bash passes as $2 (it may be empty) — and
    # let the binary itself decide what fits there. A loop rather than mapfile:
    # macOS still ships bash 3.2.
    local candidate
    COMPREPLY=()
    while IFS= read -r candidate; do
        [[ -n $candidate ]] && COMPREPLY+=("$candidate")
    done < <(command alors --complete \
        "${COMP_WORDS[@]:1:COMP_CWORD-1}" "$2" 2>/dev/null)
    # Nothing to offer: the word is a task argument, usually a file name. An
    # empty COMPREPLY hands it to bash's own file completion (`-o default`).
}

complete -o default -F _alors alors
