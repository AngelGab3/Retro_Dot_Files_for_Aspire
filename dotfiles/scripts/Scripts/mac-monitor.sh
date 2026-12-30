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

# Si se ejecuta desde SSH, detectar automáticamente la sesión gráfica de Sway/XWayland
if [[ -z "${XDG_RUNTIME_DIR:-}" ]]; then
  export XDG_RUNTIME_DIR="/run/user/$(id -u)"
fi

if [[ -z "${DISPLAY:-}" ]]; then
  for sock in /tmp/.X11-unix/X*; do
    if [[ -S "${sock}" ]]; then
      export DISPLAY=":${sock##*/X}"
      break
    fi
  done
fi

if [[ -z "${WAYLAND_DISPLAY:-}" && -d "${XDG_RUNTIME_DIR}" ]]; then
  for sock in "${XDG_RUNTIME_DIR}"/wayland-*; do
    if [[ -S "${sock}" && "${sock}" != *.lock ]]; then
      export WAYLAND_DISPLAY="${sock##*/}"
      break
    fi
  done
fi

export LIBVA_DRIVER_NAME=iHD
export QT_QPA_PLATFORM=xcb
exec "${MOONLIGHT_BIN}" "$@"
