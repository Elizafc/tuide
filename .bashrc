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

alias xrdb-merge='xrdb -merge ~/.config/X11/Xresources'

alias cat='bat'

alias grep='grep --color=auto'

alias vim='nvim'
alias vi='sudo -E nvim'

# dwm
alias cdwm='nvim ~/suckless/dwm/config.h'
alias mdwm='cd ~/suckless/dwm; sudo make clean install; cd -' 

# st
alias cst='nvim ~/suckless/st/config.h' 
alias mst='cd ~/suckless/st; sudo make clean install; cd -' 

# dmenu
alias cdmenu='nvim ~/suckless/dmenu/config.h' 
alias mdmenu='cd ~/suckless/dmenu; sudo make clean install; cd -' 

# slstatus
alias cslstatus='nvim ~/suckless/slstatus/config.h' 
alias mslstatus='cd ~/suckless/slstatus; sudo make clean install; cd -' 

# slock
alias cslock='nvim ~/suckless/slock/config.h' 
alias mslock='cd ~/suckless/slock; sudo make clean install; cd -' 

PS1='\[\e[38;5;71m\]\u\[\e[0m\] \[\e[37m\]in\[\e[0m\] \[\e[38;5;38m\]\w\[\e[0m\] \\$ '

if command -v tmux &> /dev/null && [ -z "$TMUX" ]; then
    tmux attach -t main || tmux new -s main
fi

fastfetch

eval "$(zoxide init bash)"
