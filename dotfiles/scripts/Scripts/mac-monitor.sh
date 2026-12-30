#!/usr/bin/env bash
# ---------------------------------------------------------------------------
# mac-monitor.sh — Lanza Moonlight con VA-API (Intel UHD 600) sobre Wayland
# ---------------------------------------------------------------------------
set -euo pipefail

MOONLIGHT_BIN="/usr/local/bin/moonlight"
if [[ ! -x "${MOONLIGHT_BIN}" ]]; then
  echo "ERROR: Falta ${MOONLIGHT_BIN}. Ejecuta: sudo ~/Aspire/scripts/10-acceso-remoto-y-monitor.sh" >&2
  exit 1
fi

export LIBVA_DRIVER_NAME=iHD
export QT_QPA_PLATFORM=wayland
exec "${MOONLIGHT_BIN}" "$@"
