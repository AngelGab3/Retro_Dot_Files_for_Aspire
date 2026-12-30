#!/usr/bin/env bash
# ---------------------------------------------------------------------------
# power-menu.sh — Cierra SwayNC y abre/alterna wlogout sin contender por foco
# ---------------------------------------------------------------------------
set -euo pipefail

# Cerrar primero el Centro de Control para liberar layer-shell/foco en Sway
if command -v swaync-client >/dev/null 2>&1; then
  swaync-client -cp >/dev/null 2>&1 || true
fi

# Comportamiento toggle: si wlogout ya está abierto, cerrarlo y salir
if pgrep -x wlogout >/dev/null 2>&1; then
  pkill -x wlogout >/dev/null 2>&1 || true
  exit 0
fi

# Pequeña pausa para que SwayNC termine su transición de cierre
sleep 0.08

LAYOUT="${HOME}/.config/wlogout/layout"
CSS="${HOME}/.cache/aspire-theme/wlogout.css"

nohup wlogout -l "${LAYOUT}" -C "${CSS}" -b 5 -T 240 -B 240 -L 120 -R 120 >/dev/null 2>&1 &
