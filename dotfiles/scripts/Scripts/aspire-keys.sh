#!/usr/bin/env bash
# ---------------------------------------------------------------------------
# aspire-keys.sh — Libro buscable de atajos en fuzzel (Super + /)
# ---------------------------------------------------------------------------
set -euo pipefail

CFG="${HOME}/.cache/aspire-theme/fuzzel.ini"
FUZZEL_ARGS=(--dmenu -p "󰌌  Atajos ▸ " --width 68 --lines 20)
[[ -f "${CFG}" ]] && FUZZEL_ARGS+=(--config "${CFG}")

cat <<'EOF' | fuzzel "${FUZZEL_ARGS[@]}" >/dev/null || true
Super + Enter / Q         Abrir terminal (foot + fish)
Super + Space             Lanzador de aplicaciones (fuzzel con iconos)
Super + P                 Centro de Control (SwayNC: sliders, DND, MPRIS)
Super + /                 Abrir este libro de atajos
Super + H/J/K/L           Mover foco entre ventanas (Vim)
Super + Shift + H/J/K/L   Mover ventana en el tiling (Vim)
Super + 1..0              Ir al workspace 1..10
Super + Shift + 1..0      Enviar ventana al workspace 1..10
Super + C / Shift + Q     Cerrar ventana activa
Super + F                 Pantalla completa
Super + S                 Flotar / acoplar ventana y centrarla
Super + R                 Modo redimensionar (h/j/k/l, Esc salir)
Super + W                 Selector visual de wallpapers (con miniaturas)
Super + Alt + W           Rotar wallpaper rápidamente
Super + Shift + W         Selector de tema (6 presets + OKLab Oscuro/Claro)
Super + D                 Modo Lectura (3600K + perfil papel e-ink Zathura)
Super + Z                 Focus Mode (DND en SwayNC + Pomodoro nativo Rust)
Super + N                 Quick Note flotante (~/Notes/quick-notes.md)
Super + V                 Historial de portapapeles
Print                     Captura pantalla completa (guardar)
Super + Shift + S         Captura de región (guardar + portapapeles)
Shift + Print             Captura de región (solo portapapeles)
Super + Escape            Bloquear pantalla (swaylock pre-difuminado)
Super + Shift + E         Menú de energía (wlogout con iconos SVG)
Super + Shift + R         Recargar configuración de Sway
Touchpad 3 dedos izq/der  Cambiar entre workspaces
EOF
