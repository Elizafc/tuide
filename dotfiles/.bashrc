#
# ~/.bashrc
#

export MANPAGER="bat -l man -p'"
export EDITOR=nvim
export VISUAL=nvim
export PATH="$HOME/.local/bin:$PATH"

# If not running interactively, don't do anything
[[ $- != *i* ]] && return

set -o vi

alias neofetch='fastfetch'

# alias ls='ls --color=auto'
alias ls='eza --icons'
alias ll='eza -lh --icons --git'
alias la='eza -lah --icons --git'

zls ()
{
    ls $(zoxide query "$1")
}

alias cat='bat'

alias grep='grep --color=auto'

alias vim='nvim'
alias vi='sudo -E nvim'

PS1='\[\e[38;5;71m\]\u\[\e[0m\] \[\e[37m\]in\[\e[0m\] \[\e[38;5;38m\]\w\[\e[0m\] \\$ '

if command -v tmux &> /dev/null && [ -z "$TMUX" ]; then
    tmux attach -t main || tmux new -s main
fi

fastfetch

eval "$(zoxide init bash)"
