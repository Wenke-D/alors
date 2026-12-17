#compdef alors
# zsh completion for alors — https://github.com/Wenke-D/alors
#
# Install it once, into a directory on your $fpath:
#     alors --completion-script zsh > ~/.zfunc/_alors
# with `fpath+=(~/.zfunc)` before `compinit` in ~/.zshrc.

_alors() {
    # Hand alors every word typed so far, the one under the cursor last (it may
    # be empty), and let the binary itself decide what fits there.
    local -a candidates
    if candidates=( ${(f)"$(command alors --complete \
            "${(@)words[2,CURRENT-1]}" "${words[CURRENT]}" 2>/dev/null)"} ); then
        # Exactly these, even when that's none: a task, a namespace or a flag
        # is never a file name.
        compadd -a candidates
    else
        # alors says a file name goes here: a task's argument, or the path
        # after --taskfile.
        _files
    fi
}

_alors "$@"
