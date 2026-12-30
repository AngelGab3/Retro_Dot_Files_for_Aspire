#!/usr/bin/env bash
# ---------------------------------------------------------------------------
# 02-reclamar-swap-lvm.sh — Elimina el swap en eMMC y lo suma a / (LVM en vivo)
# Esquema objetivo: VG=Aspire-vg | swap_1 (2.91G) -> root (53.41G + 2.91G)
# Requiere que ZRAM (/dev/zram0) ya esté activo (01-optimizar-n4020.sh).
# Uso: sudo ./02-reclamar-swap-lvm.sh [--yes]
# ---------------------------------------------------------------------------
set -euo pipefail
export PATH="/usr/sbin:/sbin:$PATH"

if [[ "${EUID}" -ne 0 ]]; then
  echo "ERROR: Ejecuta este script con sudo: sudo $0" >&2
  exit 1
fi

VG_NAME="Aspire-vg"
SWAP_LV="/dev/${VG_NAME}/swap_1"
SWAP_MAPPER="/dev/mapper/Aspire--vg-swap_1"
ROOT_LV="/dev/${VG_NAME}/root"
ASSUME_YES=0

if [[ "${1:-}" == "--yes" ]]; then
  ASSUME_YES=1
fi

# Salvaguarda 1: No quitar el swap de disco si ZRAM aún no está activo
if ! swapon --show=NAME --noheadings | grep -qx "/dev/zram0"; then
  echo "ABORTADO: /dev/zram0 no está activo todavía." >&2
  echo "Ejecuta primero: sudo ./01-optimizar-n4020.sh" >&2
  exit 1
fi

# Salvaguarda 2: Idempotencia si el LV swap_1 ya fue reclamado antes
if ! lvs "${SWAP_LV}" >/dev/null 2>&1; then
  echo "El volumen ${SWAP_LV} ya no existe (parece que el espacio ya fue reclamado)."
  lvs
  df -h /
  exit 0
fi

echo "=== Estado actual antes de reclamar ${SWAP_LV} hacia ${ROOT_LV} ==="
lvs
df -h /
swapon --show

if [[ "${ASSUME_YES}" -ne 1 ]]; then
  read -r -p "¿Desactivar y eliminar ${SWAP_LV} y expandir ${ROOT_LV} al 100%? [s/N] " resp
  if [[ ! "${resp}" =~ ^[sS]$ ]]; then
    echo "Operación cancelada por el usuario."
    exit 0
  fi
fi

echo ""
echo "==> [1/6] Desactivando swap en eMMC (${SWAP_MAPPER})"
swapoff "${SWAP_MAPPER}" 2>/dev/null || true

echo "==> [2/6] Comentando entrada de swap en /etc/fstab"
if [[ ! -f /etc/fstab.pre-swap-removal.bak ]]; then
  cp -a /etc/fstab /etc/fstab.pre-swap-removal.bak
fi
sed -i -E 's|^([^#].*Aspire--vg-swap_1.*)$|# \1|' /etc/fstab

echo "==> [3/6] Eliminando volumen lógico ${SWAP_LV}"
lvremove -y "${SWAP_LV}"

echo "==> [4/6] Expandiendo ${ROOT_LV} y el sistema de archivos ext4 en caliente"
lvextend -l +100%FREE -r "${ROOT_LV}"

echo "==> [5/6] Configurando RESUME=none y actualizando initramfs"
mkdir -p /etc/initramfs-tools/conf.d
echo "RESUME=none" > /etc/initramfs-tools/conf.d/resume
update-initramfs -u

echo "==> [6/6] Recargando systemd y ejecutando TRIM en /"
systemctl daemon-reload
fstrim -v /

printf '\n=== Verificación final ===\n'
lvs
df -h /
swapon --show
zramctl
echo ""
echo "Listo. Reinicia la Acer una vez para comprobar que el arranque es rápido y limpio."
