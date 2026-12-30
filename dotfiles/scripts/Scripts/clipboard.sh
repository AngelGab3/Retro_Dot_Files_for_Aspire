#!/usr/bin/env bash
# ---------------------------------------------------------------------------
# clipboard.sh — Historial de portapapeles ligero (Super + V)
# Usa cliphist si está instalado; si no, fallback en texto plano (últimas 30).
# Uso: clipboard.sh {watch|pick|store-text}
# ---------------------------------------------------------------------------
set -euo pipefail

CACHE_DIR="${HOME}/.cache/aspire-theme"
HIST_FILE="${CACHE_DIR}/clipboard.txt"
CFG="${CACHE_DIR}/fuzzel.ini"
ACTION="${1:-pick}"

mkdir -p "${CACHE_DIR}"

case "${ACTION}" in
  "watch")
    if command -v cliphist >/dev/null 2>&1; then
      exec wl-paste --watch cliphist store
    else
      touch "${HIST_FILE}"
      exec wl-paste --type text --watch "${HOME}/Scripts/clipboard.sh" store-text
    fi
    ;;
  "store-text")
    text="$(cat | tr '\n' ' ' | sed 's/[[:space:]]\+/ /g; s/^ //; s/ $//')"
    [[ -z "${text}" ]] && exit 0
    tmp="$(mktemp)"
    printf '%s\n' "${text}" > "${tmp}"
    if [[ -f "${HIST_FILE}" ]]; then
      grep -Fxv "${text}" "${HIST_FILE}" | head -n 29 >> "${tmp}" || true
    fi
    mv "${tmp}" "${HIST_FILE}"
    ;;
  "pick")
    FUZZEL_ARGS=(--dmenu -p "CLIP ▸ " --width 58 --lines 14)
    [[ -f "${CFG}" ]] && FUZZEL_ARGS+=(--config "${CFG}")
    if command -v cliphist >/dev/null 2>&1; then
      sel="$(cliphist list | fuzzel "${FUZZEL_ARGS[@]}" || true)"
      [[ -n "${sel}" ]] && printf '%s\n' "${sel}" | cliphist decode | wl-copy
    else
      touch "${HIST_FILE}"
      sel="$(fuzzel "${FUZZEL_ARGS[@]}" < "${HIST_FILE}" || true)"
      [[ -n "${sel}" ]] && printf '%s' "${sel}" | wl-copy
    fi
    ;;
  *)
    echo "Uso: $0 {watch|pick}" >&2
    exit 1
    ;;
esac
