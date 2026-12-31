#!/usr/bin/env bash
# ---------------------------------------------------------------------------
# 11-wifi-24ghz.sh — Cambia la Aspire a 2.4 GHz (MEGACABLE-F19F) con más señal
# Equipo: Acer Aspire 1 (A114-32) | Debian 13 Trixie | Script idempotente
# Uso: sudo ~/Aspire/scripts/11-wifi-24ghz.sh
# ---------------------------------------------------------------------------
set -euo pipefail
export PATH="/usr/sbin:/sbin:$PATH"

if [[ "${EUID}" -ne 0 ]]; then
  echo "ERROR: Ejecuta este script con sudo: sudo $0" >&2
  exit 1
fi

IFACE="wlp3s0"
SRC_PROFILE="MEGACABLE-F19F-5G"
TARGET_SSID="MEGACABLE-F19F"

step() { printf '\n==> %s\n' "$1"; }

step "[1/3] Obteniendo contraseña WPA2 sin imprimirla en pantalla"
PSK=""
if nmcli -t -f NAME con show | grep -qx "${SRC_PROFILE}"; then
  PSK="$(nmcli -s -g 802-11-wireless-security.psk con show "${SRC_PROFILE}" 2>/dev/null || true)"
fi

if [[ -z "${PSK}" ]]; then
  if [[ -t 0 ]]; then
    read -rs -p "Introduce la contraseña Wi-Fi de ${TARGET_SSID}: " PSK
    printf '\n'
  fi
fi

if [[ -z "${PSK}" ]]; then
  echo "ERROR: No se pudo obtener la contraseña de ${TARGET_SSID}." >&2
  exit 1
fi

step "[2/3] Configurando perfil ${TARGET_SSID} (prioridad 10, power_save off)"
if nmcli -t -f NAME con show | grep -qx "${TARGET_SSID}"; then
  nmcli con modify "${TARGET_SSID}" \
    connection.interface-name "${IFACE}" \
    connection.autoconnect yes \
    connection.autoconnect-priority 10 \
    802-11-wireless.ssid "${TARGET_SSID}" \
    802-11-wireless.powersave 2 \
    802-11-wireless-security.key-mgmt wpa-psk \
    802-11-wireless-security.psk "${PSK}"
else
  nmcli con add type wifi ifname "${IFACE}" con-name "${TARGET_SSID}" ssid "${TARGET_SSID}" \
    connection.autoconnect yes \
    connection.autoconnect-priority 10 \
    802-11-wireless.powersave 2 \
    wifi-sec.key-mgmt wpa-psk \
    wifi-sec.psk "${PSK}"
fi
unset PSK

# Mantener 5G como respaldo con menor prioridad
if nmcli -t -f NAME con show | grep -qx "${SRC_PROFILE}"; then
  nmcli con modify "${SRC_PROFILE}" connection.autoconnect-priority 0 || true
fi

step "[3/3] Conectando a ${TARGET_SSID} y verificando señal"
nmcli con up "${TARGET_SSID}"
if command -v iw >/dev/null 2>&1; then
  iw dev "${IFACE}" set power_save off 2>/dev/null || true
  printf '\n--- Señal Wi-Fi ---\n'
  iw dev "${IFACE}" link || true
fi
printf '\n--- Dirección IP ---\n'
ip -br addr show "${IFACE}" || true
printf '\nListo. Si ${TARGET_SSID} usa la misma IP, SSH/AirPrint siguen igual (y mucho más estables).\n'
