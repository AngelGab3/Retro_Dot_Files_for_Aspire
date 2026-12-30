# Fish — Shell moderno y rápido para Celeron N4020 (Aspire Shell v2)
set -g fish_greeting

# Rutas de binarios Rust y scripts ligeros
fish_add_path -g "$HOME/.local/bin" "$HOME/Scripts"

# Editor predeterminado
set -gx EDITOR nvim
set -gx VISUAL nvim

# Alias modernos
alias v='nvim'
alias ff='fastfetch'
alias ll='ls -lh --color=auto'
alias la='ls -lah --color=auto'
alias doctor='aspire-doctor'
alias tema='aspire-theme'
alias wall='aspire-wall'
alias pomo='aspire-pomo'
alias notes='nvim ~/Notes/quick-notes.md'
alias keys='~/Scripts/aspire-keys.sh'
alias cls='clear'

# Prompt limpio con iconos Nerd Font (sin subprocesos lentos salvo git opcional)
function fish_prompt
    set -l last_status $status
    set_color cyan
    echo -n "󰉋 "
    set_color blue
    echo -n (prompt_pwd)
    if command -sq git; and git rev-parse --is-inside-work-tree >/dev/null 2>&1
        set -l branch (git branch --show-current 2>/dev/null)
        if test -n "$branch"
            set_color magenta
            echo -n "  $branch"
        end
    end
    if test $last_status -ne 0
        set_color red
        echo -n "  $last_status"
    end
    set_color yellow
    echo -n " ❯ "
    set_color normal
end

# Integración ligera con fzf si está instalado
if type -q fzf
    set -gx FZF_DEFAULT_OPTS "--layout=reverse --border=rounded --prompt='󰍉 '"
end
