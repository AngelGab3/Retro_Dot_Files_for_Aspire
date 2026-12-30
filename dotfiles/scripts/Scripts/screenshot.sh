#!/usr/bin/env bash
# ---------------------------------------------------------------------------
# screenshot.sh — Capturas para Sway (grim + slurp + wl-clipboard)
# Uso: screenshot.sh {p|s|sf}
#   p  — Pantalla completa (guardar en ~/Pictures/Screenshots)
#   s  — Selección de región (guardar + copiar al portapapeles)
#   sf — Selección de región (solo portapapeles)
# ---------------------------------------------------------------------------
set -euo pipefail

DIR="${HOME}/Pictures/Screenshots"
NAME="shot_$(date +%Y%m%d_%H%M%S).png"
mkdir -p "${DIR}"

case "${1:-s}" in
  p)
    grim "${DIR}/${NAME}"
    notify-send "Captura guardada" "${NAME}" >/dev/null 2>&1 || true
    ;;
  s)
    region="$(slurp || true)"
    [[ -z "${region}" ]] && exit 0
    grim -g "${region}" "${DIR}/${NAME}"
    wl-copy < "${DIR}/${NAME}"
    notify-send "Captura (guardada + copiada)" "${NAME}" >/dev/null 2>&1 || true
    ;;
  sf)
    region="$(slurp || true)"
    [[ -z "${region}" ]] && exit 0
    grim -g "${region}" - | wl-copy
    notify-send "Captura" "Región copiada al portapapeles" >/dev/null 2>&1 || true
    ;;
  *)
    echo "Uso: $0 {p|s|sf}" >&2
    exit 1
    ;;
esac
