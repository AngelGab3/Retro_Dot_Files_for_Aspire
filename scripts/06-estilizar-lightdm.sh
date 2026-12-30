#!/usr/bin/env bash
# ---------------------------------------------------------------------------
# 06-estilizar-lightdm.sh — Estiliza la pantalla de login LightDM GTK Greeter
# Aplica el fondo Sequoia Mist Night, iconos Papirus-Dark y paleta oscura limpia.
# Uso: sudo ~/Aspire/scripts/06-estilizar-lightdm.sh
# ---------------------------------------------------------------------------
set -euo pipefail
export PATH="/usr/sbin:/sbin:$PATH"

if [[ "${EUID}" -ne 0 ]]; then
  echo "ERROR: Ejecuta este script con sudo: sudo $0" >&2
  exit 1
fi

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_DIR="$(cd "${SCRIPT_DIR}/.." && pwd)"
BG_SRC="${REPO_DIR}/assets/wallpapers/03-sequoia-mist-night.png"
AVATAR_SRC="${REPO_DIR}/assets/mascot/aspire-cat-fastfetch.png"
DST_DIR="/usr/share/backgrounds/aspire"
CONF="/etc/lightdm/lightdm-gtk-greeter.conf"
BACKUP="${CONF}.bak.$(date +%Y%m%d_%H%M%S)"

if [[ ! -f "${BG_SRC}" ]]; then
  echo "ERROR: No se encontró ${BG_SRC}" >&2
  exit 1
fi

mkdir -p "${DST_DIR}"
install -m 644 "${BG_SRC}" "${DST_DIR}/sequoia-mist-night.png"
if [[ -f "${AVATAR_SRC}" ]]; then
  install -m 644 "${AVATAR_SRC}" "${DST_DIR}/aspire-cat.png"
fi

if [[ -f "${CONF}" ]]; then
  cp "${CONF}" "${BACKUP}"
  echo "Respaldo creado en: ${BACKUP}"
fi

# Elegir fuente disponible
FONT_NAME="Inter 11"
if ! fc-list : family 2>/dev/null | grep -qx "Inter"; then
  FONT_NAME="Noto Sans 11"
fi

cat > "${CONF}" <<EOF
[greeter]
background = ${DST_DIR}/sequoia-mist-night.png
icon-theme-name = Papirus-Dark
font-name = ${FONT_NAME}
xft-antialias = true
xft-rgba = rgb
hide-user-image = false
default-user-image = ${DST_DIR}/aspire-cat.png
indicators = ~host;~spacer;~clock;~spacer;~session;~a11y;~power
clock-format = %H:%M  ·  %a %d %b
position = 50%,center 52%,center
panel-position = top
screensaver-timeout = 180
EOF

echo "LightDM actualizado con fondo Sequoia Mist Night, iconos Papirus-Dark y avatar gato cozy."
echo "El cambio se verá la próxima vez que cierres sesión o reinicies."
