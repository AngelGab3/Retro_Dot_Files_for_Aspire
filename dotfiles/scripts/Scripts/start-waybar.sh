#!/usr/bin/env bash
# ---------------------------------------------------------------------------
# start-waybar.sh — Arranca o reinicia el dock flotante inferior Waybar
# ---------------------------------------------------------------------------
set -euo pipefail

BIN="${HOME}/.local/bin"
"${BIN}/aspire-theme" ensure

pkill -x waybar >/dev/null 2>&1 || true
pkill -fx 'swaync-client -swb' >/dev/null 2>&1 || true
for _ in $(seq 1 15); do
  pgrep -x waybar >/dev/null 2>&1 || break
  sleep 0.1
done

env PATH="${BIN}:${PATH}" waybar \
  -c "${HOME}/.config/waybar/config.jsonc" \
  -s "${HOME}/.cache/aspire-theme/waybar.css" \
  >/dev/null 2>&1 &
disown || true
