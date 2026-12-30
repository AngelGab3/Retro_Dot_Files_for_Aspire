#!/usr/bin/env bash
# ---------------------------------------------------------------------------
# 08-sistema-energia-luks.sh — Energía sin contraseña, tapa y TPM 2.0 (Clevis)
# Equipo: Acer Aspire 1 (A114-32) | Debian 13 Trixie | Script idempotente
# Uso: sudo ~/Aspire/scripts/08-sistema-energia-luks.sh
# ---------------------------------------------------------------------------
set -euo pipefail
export PATH="/usr/sbin:/sbin:$PATH"

if [[ "${EUID}" -ne 0 ]]; then
  echo "ERROR: Ejecuta este script con sudo: sudo $0" >&2
  exit 1
fi

step() { printf '\n==> %s\n' "$1"; }

step "[1/4] Configurando regla Polkit para apagar/reiniciar/suspender sin bloqueo"
mkdir -p /etc/polkit-1/rules.d
cat > /etc/polkit-1/rules.d/49-aspire-power.rules <<'EOF'
// Aspire Shell v2 — Permitir acciones de energía desde sesión local activa
// sin que inhibidores (apps o sesiones SSH) bloqueen wlogout silenciosamente.
polkit.addRule(function(action, subject) {
    var allowed = [
        "org.freedesktop.login1.power-off",
        "org.freedesktop.login1.power-off-multiple-sessions",
        "org.freedesktop.login1.power-off-ignore-inhibit",
        "org.freedesktop.login1.reboot",
        "org.freedesktop.login1.reboot-multiple-sessions",
        "org.freedesktop.login1.reboot-ignore-inhibit",
        "org.freedesktop.login1.suspend",
        "org.freedesktop.login1.suspend-multiple-sessions",
        "org.freedesktop.login1.suspend-ignore-inhibit",
        "org.freedesktop.login1.hibernate",
        "org.freedesktop.login1.hibernate-multiple-sessions",
        "org.freedesktop.login1.hibernate-ignore-inhibit"
    ];
    if (allowed.indexOf(action.id) >= 0 &&
        subject.active &&
        subject.local &&
        subject.isInGroup("sudo")) {
        return polkit.Result.YES;
    }
});
EOF
chmod 644 /etc/polkit-1/rules.d/49-aspire-power.rules

step "[2/4] Desactivando suspensión al cerrar la tapa (systemd-logind)"
mkdir -p /etc/systemd/logind.conf.d
cat > /etc/systemd/logind.conf.d/99-aspire-lid.conf <<'EOF'
[Login]
HandleLidSwitch=ignore
HandleLidSwitchExternalPower=ignore
HandleLidSwitchDocked=ignore
EOF
chmod 644 /etc/systemd/logind.conf.d/99-aspire-lid.conf
# Recargar logind con SIGHUP (NO usar restart para no matar la sesión de Sway)
if systemctl is-active systemd-logind >/dev/null 2>&1; then
  systemctl kill -s HUP systemd-logind
fi

step "[3/4] Retirando dropbear-initramfs (no necesario en uso portátil Wi-Fi)"
rm -f \
  /etc/initramfs-tools/conf.d/99-aspire-dropbear.conf \
  /etc/dropbear/initramfs/dropbear.conf \
  /etc/dropbear/initramfs/authorized_keys

DB_STATUS="$(dpkg-query -W -f='${Status}' dropbear-initramfs 2>/dev/null || true)"
if [[ "${DB_STATUS}" == "install ok installed" ]]; then
  apt-get purge -y dropbear-initramfs
  echo "dropbear-initramfs desinstalado."
else
  echo "dropbear-initramfs ya no está instalado."
fi

step "[4/4] Configurando auto-desbloqueo LUKS con TPM 2.0 (clevis-tpm2)"
LUKS_DEV="$(lsblk -rnpo NAME,FSTYPE | awk '$2=="crypto_LUKS" {print $1; exit}' || true)"
if [[ ! -e /dev/tpmrm0 ]]; then
  echo "ERROR: No se encontró /dev/tpmrm0 (TPM 2.0)." >&2
  exit 1
fi
if [[ -z "${LUKS_DEV}" || ! -b "${LUKS_DEV}" ]]; then
  echo "ERROR: No se detectó una partición crypto_LUKS." >&2
  exit 1
fi
echo "Partición LUKS detectada: ${LUKS_DEV}"

apt-get update
apt-get install -y --no-install-recommends \
  clevis \
  clevis-tpm2 \
  clevis-luks \
  clevis-initramfs

CLEVIS_SLOTS="$(clevis luks list -d "${LUKS_DEV}" 2>/dev/null || true)"
if grep -q "tpm2" <<<"${CLEVIS_SLOTS}"; then
  echo "TPM 2.0 ya está vinculado a ${LUKS_DEV}."
else
  echo "Vinculando TPM 2.0 a ${LUKS_DEV} (PCR sha256: 0,1,7)."
  echo "Introduce tu contraseña LUKS actual una sola vez (seguirá funcionando como respaldo):"
  clevis luks bind -d "${LUKS_DEV}" tpm2 '{"pcr_bank":"sha256","pcr_ids":"0,1,7"}'
fi

update-initramfs -u -k all

INITRD="/boot/initrd.img-$(uname -r)"
CLEVIS_COUNT="$(lsinitramfs "${INITRD}" | grep -c clevis || true)"
if [[ "${CLEVIS_COUNT}" -eq 0 ]]; then
  echo "ERROR: clevis no aparece dentro de ${INITRD}." >&2
  exit 1
fi

apt-get autoremove -y >/dev/null 2>&1 || true
apt-get clean

printf '\n--- Resumen de verificación ---\n'
printf '  Polkit energía:      %s\n' "/etc/polkit-1/rules.d/49-aspire-power.rules"
printf '  Logind tapa:         %s (recargado vía SIGHUP)\n' "/etc/systemd/logind.conf.d/99-aspire-lid.conf"
printf '  Dropbear initramfs:  retirado\n'
printf '  LUKS TPM 2.0:        vinculado en %s (pcr sha256: 0,1,7)\n' "${LUKS_DEV}"
printf '  Entradas clevis:     %s en %s\n' "${CLEVIS_COUNT}" "${INITRD}"
printf '\nNota: Tu contraseña LUKS original sigue activa como respaldo si cambias BIOS o kernel.\n'
