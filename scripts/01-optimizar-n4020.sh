#!/usr/bin/env bash
# ---------------------------------------------------------------------------
# 01-optimizar-n4020.sh — Optimización esencial para Acer Aspire 1 (A114-32)
# Hardware objetivo: Intel Celeron N4020 | 4 GB RAM | 64 GB eMMC | Debian 13
# Script idempotente: puede ejecutarse más de una vez sin duplicar ajustes.
# Uso: sudo ./01-optimizar-n4020.sh
# ---------------------------------------------------------------------------
set -euo pipefail
export PATH="/usr/sbin:/sbin:$PATH"

if [[ "${EUID}" -ne 0 ]]; then
  echo "ERROR: Ejecuta este script con sudo: sudo $0" >&2
  exit 1
fi

step() { printf '\n==> %s\n' "$1"; }

step "[1/6] Instalando paquetes nativos .deb (sin recomendados innecesarios)"
apt-get update
apt-get install -y --no-install-recommends \
  zram-tools \
  tlp \
  tlp-rdw \
  vainfo \
  intel-media-va-driver \
  git \
  rsync

step "[2/6] Configurando ZRAM (zstd) y parámetros sysctl para 4 GB RAM"
cat <<'EOF' > /etc/default/zramswap
# ZRAM comprimido en RAM para evitar escrituras lentas de swap en la eMMC.
ALGO=zstd
PERCENT=60
PRIORITY=100
EOF

cat <<'EOF' > /etc/sysctl.d/99-aspire-zram.conf
# Ajustes recomendados para usar ZRAM (swap comprimido en RAM)
vm.swappiness = 150
vm.page-cluster = 0
vm.watermark_boost_factor = 0
vm.watermark_scale_factor = 125
EOF

sysctl --system >/dev/null
systemctl enable --now zramswap.service
systemctl restart zramswap.service

step "[3/6] Optimizando salud y escrituras en eMMC (TRIM, LVM, noatime, journald)"
systemctl enable --now fstrim.timer

# Habilitar issue_discards en LVM para que los bloques liberados lleguen hasta la eMMC
if [[ -f /etc/lvm/lvm.conf ]]; then
  current_discard="$(lvmconfig devices/issue_discards 2>/dev/null | awk -F= '{print $2}' | tr -d ' ' || true)"
  if [[ "${current_discard}" == "0" ]]; then
    if [[ ! -f /etc/lvm/lvm.conf.aspire.bak ]]; then
      cp -a /etc/lvm/lvm.conf /etc/lvm/lvm.conf.aspire.bak
    fi
    sed -i -E 's/^([[:space:]]*issue_discards[[:space:]]*=[[:space:]]*)0$/\11/' /etc/lvm/lvm.conf
    echo "LVM issue_discards actualizado a 1 (respaldo en /etc/lvm/lvm.conf.aspire.bak)."
  else
    echo "LVM issue_discards ya está configurado (valor=${current_discard})."
  fi
fi

# Añadir noatime a la partición raíz (/) en /etc/fstab para evitar escrituras al leer archivos
if awk '$2 == "/" && $1 !~ /^#/ { found=1; if ($4 !~ /(^|,)noatime(,|$)/) exit 10 }' /etc/fstab; then
  echo "La raíz / ya tiene noatime en /etc/fstab."
else
  if [[ ! -f /etc/fstab.aspire.bak ]]; then
    cp -a /etc/fstab /etc/fstab.aspire.bak
  fi
  sed -i -E 's|^(/dev/mapper/Aspire--vg-root[[:space:]]+/[[:space:]]+ext4[[:space:]]+)errors=remount-ro|\1noatime,errors=remount-ro|' /etc/fstab
  systemctl daemon-reload
  mount -o remount,noatime /
  echo "Añadido noatime a / en /etc/fstab y remontado en caliente."
fi

# Limitar tamaño de logs de systemd-journald para proteger los 64 GB eMMC
mkdir -p /etc/systemd/journald.conf.d
cat <<'EOF' > /etc/systemd/journald.conf.d/99-aspire-size.conf
[Journal]
SystemMaxUse=100M
SystemMaxFileSize=20M
EOF
systemctl restart systemd-journald
journalctl --vacuum-size=100M

step "[4/6] Activando gestión energética con TLP"
mkdir -p /etc/tlp.d
cat <<'EOF' > /etc/tlp.d/99-aspire-wifi.conf
# El chip Qualcomm Atheros (ath10k) de la A114-32 suele perder paquetes ARP/SSH
# entrantes cuando TLP activa el ahorro agresivo de energía Wi-Fi en batería.
WIFI_PWR_ON_AC=off
WIFI_PWR_ON_BAT=off
EOF
systemctl enable --now tlp.service
systemctl mask systemd-rfkill.service systemd-rfkill.socket >/dev/null 2>&1 || true

step "[5/6] Optimizando Firefox ESR para Intel UHD 600 (VA-API, sin AV1) y eMMC"
FF_PREFS="/etc/firefox-esr/firefox-esr.js"
if [[ -f "${FF_PREFS}" ]]; then
  if grep -q "// BEGIN ASPIRE-N4020" "${FF_PREFS}"; then
    echo "Bloque ASPIRE-N4020 ya existe en ${FF_PREFS}; sin cambios."
  else
    cat <<'EOF' >> "${FF_PREFS}"

// BEGIN ASPIRE-N4020
// Intel UHD 600 no decodifica AV1 por hardware: desactivarlo fuerza H.264/VP9 vía VA-API.
pref("media.av1.enabled", false);
pref("media.ffmpeg.vaapi.enabled", true);
pref("gfx.webrender.all", true);
// Evitar desgaste y lentitud de caché en eMMC usando caché en RAM.
pref("browser.cache.disk.enable", false);
pref("browser.cache.memory.enable", true);
pref("browser.sessionstore.interval", 60000);
// END ASPIRE-N4020
EOF
    echo "Preferencias de rendimiento añadidas a ${FF_PREFS}."
  fi
else
  echo "No se encontró ${FF_PREFS}; se omite el ajuste de Firefox ESR."
fi

step "[6/6] Limpieza de paquetes/caché APT y verificación final"
apt-get autoremove -y
apt-get clean

printf '\n--- zramctl ---\n'
zramctl || true
printf '\n--- swapon --show ---\n'
swapon --show || true
printf '\n--- vainfo (H264 / HEVC / VP9) ---\n'
vainfo --display drm --device /dev/dri/renderD128 2>/dev/null \
  | grep -E 'Driver version|H264|HEVC|VP9' || true
printf '\n--- LVM issue_discards ---\n'
lvmconfig devices/issue_discards || true
printf '\n--- Uso de disco en / ---\n'
df -h /

echo ""
echo "Listo. Reinicia Firefox ESR para aplicar VA-API/AV1 y luego ejecuta 02-reclamar-swap-lvm.sh."
