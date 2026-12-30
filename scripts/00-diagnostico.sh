#!/usr/bin/env bash
# ---------------------------------------------------------------------------
# 00-diagnostico.sh — Inspección inicial de solo lectura (Acer Aspire 1 A114-32)
# No modifica ningún archivo ni configuración del sistema.
# ---------------------------------------------------------------------------
set -u
# En Debian, herramientas como swapon/lvs/vgs viven en /usr/sbin (fuera del PATH del usuario normal)
export PATH="/usr/sbin:/sbin:$PATH"

sep() { printf '\n=== %s ===\n' "$1"; }

sep "Sistema y red"
printf 'Usuario:  %s\n' "$(whoami)"
printf 'Hostname: %s\n' "$(hostname)"
printf 'Kernel:   %s\n' "$(uname -r)"
ip -br a
printf 'SSH:      %s\n' "$(systemctl is-active ssh 2>/dev/null || echo 'no activo')"

sep "Memoria y swap"
free -h
swapon --show || true

sep "Discos, particiones y espacio"
lsblk -o NAME,SIZE,TYPE,FSTYPE,MOUNTPOINTS
df -h / /boot /boot/efi 2>/dev/null || df -h /

sep "Volúmenes LVM (requiere sudo)"
sudo vgs
sudo lvs

sep "/etc/crypttab (verifica si incluye discard)"
cat /etc/crypttab

sep "/etc/fstab (revisa noatime y swap)"
cat /etc/fstab

sep "Paquetes clave ya instalados"
dpkg -l intel-microcode firefox-esr intel-media-va-driver tlp zram-tools 2>/dev/null \
  | awk '/^ii/{print $2, $3}' || true
