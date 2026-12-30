#!/usr/bin/env bash
# ---------------------------------------------------------------------------
# 05-instalar-v2-deps.sh — Dependencias nativas (.deb) para Aspire Shell v2
# Equipo: Acer Aspire 1 (A114-32) | Debian 13 Trixie | Cero Snaps
# Uso: sudo ~/Aspire/scripts/05-instalar-v2-deps.sh
# ---------------------------------------------------------------------------
set -euo pipefail
export PATH="/usr/sbin:/sbin:$PATH"

if [[ "${EUID}" -ne 0 ]]; then
  echo "ERROR: Ejecuta este script con sudo: sudo $0" >&2
  exit 1
fi

step() { printf '\n==> %s\n' "$1"; }

step "[1/4] Actualizando índices APT"
apt-get update

CORE_V2=(
  sway-notification-center
  wlogout
  papirus-icon-theme
  nwg-look
  playerctl
  rustc
  cargo
  fonts-noto-core
  fonts-noto-color-emoji
)

OPT_CANDIDATES=(
  fastfetch
  fonts-inter
  fonts-inter-variable
  adwaita-icon-theme
  fontconfig
  libglib2.0-bin
)

TO_INSTALL=()
for pkg in "${CORE_V2[@]}"; do
  if apt-cache show "$pkg" >/dev/null 2>&1; then
    TO_INSTALL+=("$pkg")
  else
    echo "Aviso: paquete no encontrado en APT: $pkg"
  fi
done
for pkg in "${OPT_CANDIDATES[@]}"; do
  if apt-cache show "$pkg" >/dev/null 2>&1; then
    TO_INSTALL+=("$pkg")
  fi
done

step "[2/4] Instalando paquetes nativos v2 (--no-install-recommends)"
apt-get install -y --no-install-recommends "${TO_INSTALL[@]}"

step "[3/4] Configurando permisos de brillo (regla udev backlight)"
cat > /etc/udev/rules.d/90-backlight.rules <<'EOF'
ACTION=="add|change", SUBSYSTEM=="backlight", RUN+="/usr/bin/chgrp video /sys/class/backlight/%k/brightness", RUN+="/usr/bin/chmod g+w /sys/class/backlight/%k/brightness"
EOF
if [[ -n "${SUDO_USER:-}" && "${SUDO_USER}" != "root" ]]; then
  usermod -aG video "${SUDO_USER}" || true
fi
udevadm control --reload-rules && udevadm trigger --action=add --subsystem-match=backlight && udevadm settle || true

step "[4/4] Limpieza y verificación de versiones"
apt-get autoremove -y
apt-get clean

printf '\n--- Versiones clave ---\n'
rustc --version || true
cargo --version || true
swaync --version || true
wlogout --version 2>&1 | head -n 1 || true
playerctl --version || true
fastfetch --version 2>&1 | head -n 1 || true
df -h /

echo ""
echo "Listo. Ahora ejecuta (SIN sudo): ~/Aspire/scripts/04-desplegar-dotfiles.sh"
echo "Opcional (LightDM estilizado): sudo ~/Aspire/scripts/06-estilizar-lightdm.sh"
