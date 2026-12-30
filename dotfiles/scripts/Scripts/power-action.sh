#!/usr/bin/env bash
# ---------------------------------------------------------------------------
# power-action.sh — Acciones fiables de energía para wlogout en Sway
# Uso: power-action.sh <lock|logout|suspend|reboot|shutdown>
# ---------------------------------------------------------------------------
set -euo pipefail

ACTION="${1:-}"
LOG_FILE="/tmp/aspire-power.log"

notify_err() {
  local msg="$1"
  if command -v notify-send >/dev/null 2>&1; then
    notify-send -u critical "Aspire Energía" "${msg}" >/dev/null 2>&1 || true
  fi
}

run_systemctl() {
  local verb="$1"
  local err=""

  # Intento normal sin pedir contraseña por TTY
  if err="$(systemctl "${verb}" --no-ask-password 2>&1)"; then
    return 0
  fi

  # Reintento ignorando inhibidores (ej. sesiones SSH o apps abiertas)
  local err_inh=""
  if err_inh="$(systemctl "${verb}" -i --no-ask-password 2>&1)"; then
    return 0
  fi

  {
    printf '[%s] acción=%s verb=%s\n' "$(date '+%F %T')" "${ACTION}" "${verb}"
    printf '  intento 1: %s\n' "${err}"
    printf '  intento 2 (-i): %s\n' "${err_inh}"
  } >> "${LOG_FILE}"

  notify_err "No se pudo ejecutar '${verb}'. Revisa ${LOG_FILE} o ejecuta 08-sistema-energia-luks.sh."
  return 1
}

case "${ACTION}" in
  lock)
    exec swaylock -f -C "${HOME}/.cache/aspire-theme/swaylock.conf"
    ;;
  logout)
    exec swaymsg exit
    ;;
  suspend)
    run_systemctl suspend
    ;;
  reboot)
    run_systemctl reboot
    ;;
  shutdown)
    run_systemctl poweroff
    ;;
  *)
    printf 'Uso: %s <lock|logout|suspend|reboot|shutdown>\n' "$0" >&2
    exit 1
    ;;
esac
