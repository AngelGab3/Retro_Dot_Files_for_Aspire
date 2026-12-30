#!/usr/bin/env bash
# ---------------------------------------------------------------------------
# 03-instalar-sway.sh — Instala Sway (Wayland) + core nativo ligero (.deb)
# Equipo: Acer Aspire 1 (A114-32) | Debian 13 Trixie | Cero Snaps
# Uso: sudo ./03-instalar-sway.sh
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

CORE_PKGS=(
  # Compositor Sway y utilidades Wayland
  sway
  swaybg
  swayidle
  swaylock
  xwayland
  waybar
  fuzzel
  mako-notifier
  foot
  grim
  slurp
  wl-clipboard
  brightnessctl
  gammastep
  libnotify-bin
  pavucontrol
  network-manager-gnome
  blueman
  lxpolkit
  xdg-desktop-portal-wlr
  xdg-desktop-portal-gtk
  # Gestión de dotfiles, shell, estudio y desarrollo ligero
  stow
  fish
  neovim
  zathura
  zathura-pdf-poppler
  mpv
  imv
  btop
  tmux
  ripgrep
  fd-find
  fzf
  jq
  curl
  unzip
  tree
  python3-pil
  fonts-jetbrains-mono
  fonts-font-awesome
  gcc
  make
  python3-venv
)

step "[2/4] Instalando paquetes obligatorios (.deb nativos, --no-install-recommends)"
apt-get install -y --no-install-recommends "${CORE_PKGS[@]}"

step "[3/4] Instalando paquetes opcionales disponibles en Debian 13"
OPT_CANDIDATES=(cliphist fastfetch fonts-terminus wl-clip-persist)
OPT_INSTALL=()
for pkg in "${OPT_CANDIDATES[@]}"; do
  if apt-cache show "$pkg" >/dev/null 2>&1; then
    OPT_INSTALL+=("$pkg")
  fi
done

if [[ "${#OPT_INSTALL[@]}" -gt 0 ]]; then
  echo "Opcionales detectados: ${OPT_INSTALL[*]}"
  apt-get install -y --no-install-recommends "${OPT_INSTALL[@]}"
else
  echo "No se encontraron paquetes opcionales extra."
fi

step "[4/4] Limpieza y verificación de versiones"
apt-get autoremove -y
apt-get clean

printf '\n--- Versiones instaladas ---\n'
sway --version || true
waybar --version || true
foot --version || true
fish --version || true
nvim --version | head -n 1 || true
stow --version | head -n 1 || true
printf '\n--- Uso de disco en / ---\n'
df -h /

echo ""
echo "Listo. Ahora ejecuta (SIN sudo): ~/Aspire/scripts/04-desplegar-dotfiles.sh"
