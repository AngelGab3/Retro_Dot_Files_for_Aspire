#!/usr/bin/env bash
# ---------------------------------------------------------------------------
# 07-blindar-ssh-wifi.sh — Estabilidad permanente de SSH y Wi-Fi (ath10k)
# Equipo: Acer Aspire 1 (A114-32) | Debian 13 Trixie
# Uso: sudo ~/Aspire/scripts/07-blindar-ssh-wifi.sh
# ---------------------------------------------------------------------------
set -euo pipefail
export PATH="/usr/sbin:/sbin:$PATH"

if [[ "${EUID}" -ne 0 ]]; then
  echo "ERROR: Ejecuta este script con sudo: sudo $0" >&2
  exit 1
fi

step() { printf '\n==> %s\n' "$1"; }

step "[1/4] Desactivando ahorro de energía Wi-Fi en NetworkManager"
mkdir -p /etc/NetworkManager/conf.d
cat > /etc/NetworkManager/conf.d/default-wifi-powersave-off.conf <<'EOF'
[connection]
wifi.powersave = 2
EOF
# Recargar configuración sin tirar la conexión Wi-Fi activa
if systemctl is-active NetworkManager >/dev/null 2>&1; then
  systemctl reload NetworkManager || true
fi
# Aplicar de inmediato en wlp3s0 si iw está disponible
if command -v iw >/dev/null 2>&1; then
  iw dev wlp3s0 set power_save off 2>/dev/null || true
fi
# Reafirmar configuración de TLP
if command -v tlp >/dev/null 2>&1; then
  tlp start >/dev/null 2>&1 || true
fi

step "[2/4] Configurando keepalive y respuesta rápida en sshd"
mkdir -p /etc/ssh/sshd_config.d
cat > /etc/ssh/sshd_config.d/99-aspire.conf <<'EOF'
UseDNS no
TCPKeepAlive yes
ClientAliveInterval 30
ClientAliveCountMax 4
EOF

step "[3/4] Validando sintaxis de sshd y recargando servicio"
sshd -t
if systemctl is-active ssh >/dev/null 2>&1; then
  systemctl reload ssh
elif systemctl is-active sshd >/dev/null 2>&1; then
  systemctl reload sshd
fi

step "[4/4] Verificación final"
printf '  ssh:          %s\n' "$(systemctl is-active ssh 2>/dev/null || systemctl is-active sshd 2>/dev/null || echo '?')"
printf '  avahi-daemon: %s\n' "$(systemctl is-active avahi-daemon 2>/dev/null || echo '?')"
if command -v iw >/dev/null 2>&1; then
  printf '  wlp3s0:       %s\n' "$(iw dev wlp3s0 get power_save 2>/dev/null || echo '?')"
fi
printf '\nListo. Wi-Fi power save desactivado y SSH blindado.\n'
