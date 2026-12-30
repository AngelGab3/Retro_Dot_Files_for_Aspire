#!/usr/bin/env bash
# ---------------------------------------------------------------------------
# 10-acceso-remoto-y-monitor.sh — Tailscale headless + Moonlight VA-API
# Equipo: Acer Aspire 1 (A114-32) | Debian 13 Trixie | Script idempotente
# Uso: sudo ~/Aspire/scripts/10-acceso-remoto-y-monitor.sh [--force-moonlight]
# ---------------------------------------------------------------------------
set -euo pipefail
export PATH="/usr/sbin:/sbin:$PATH"

if [[ "${EUID}" -ne 0 ]]; then
  echo "ERROR: Ejecuta este script con sudo: sudo $0" >&2
  exit 1
fi

FORCE_MOONLIGHT=0
if [[ "${1:-}" == "--force-moonlight" ]]; then
  FORCE_MOONLIGHT=1
fi

MOONLIGHT_URL="https://github.com/moonlight-stream/moonlight-qt/releases/download/v6.2.0/Moonlight-6.2.0-x86_64.AppImage"
MOONLIGHT_BIN="/usr/local/bin/moonlight"

TMP_DIR=""
cleanup() {
  if [[ -n "${TMP_DIR}" && -d "${TMP_DIR}" ]]; then
    rm -rf "${TMP_DIR}"
  fi
}
trap cleanup EXIT

step() { printf '\n==> %s\n' "$1"; }

step "[1/3] Instalando Tailscale headless (WireGuard P2P desde cualquier red)"
apt-get update
apt-get install -y --no-install-recommends curl ca-certificates

mkdir -p /usr/share/keyrings
curl -fsSL https://pkgs.tailscale.com/stable/debian/trixie.noarmor.gpg \
  -o /usr/share/keyrings/tailscale-archive-keyring.gpg
curl -fsSL https://pkgs.tailscale.com/stable/debian/trixie.tailscale-keyring.list \
  -o /etc/apt/sources.list.d/tailscale.list

apt-get update
apt-get install -y --no-install-recommends tailscale
systemctl enable --now tailscaled

step "[2/3] Instalando Moonlight-Qt AppImage con VA-API (monitor secundario Mac)"
apt-get install -y --no-install-recommends libfuse2t64

if [[ ! -x "${MOONLIGHT_BIN}" || "${FORCE_MOONLIGHT}" -eq 1 ]]; then
  TMP_DIR="$(mktemp -d)"
  APPIMAGE_TMP="${TMP_DIR}/Moonlight.AppImage"
  echo "Descargando ${MOONLIGHT_URL}..."
  curl -fL --retry 3 -o "${APPIMAGE_TMP}" "${MOONLIGHT_URL}"
  install -m 755 "${APPIMAGE_TMP}" "${MOONLIGHT_BIN}"
  echo "Moonlight instalado en ${MOONLIGHT_BIN}."
else
  echo "Moonlight ya está instalado en ${MOONLIGHT_BIN}."
fi

cat > /usr/share/applications/moonlight.desktop <<'EOF'
[Desktop Entry]
Type=Application
Name=Moonlight (Monitor Mac)
Comment=Cliente de pantalla secundaria con decodificación VA-API
Exec=env LIBVA_DRIVER_NAME=iHD QT_QPA_PLATFORM=wayland /usr/local/bin/moonlight
Icon=video-display
Terminal=false
Categories=Network;RemoteAccess;
EOF

step "[3/3] Verificando estado de Tailscale"
apt-get autoremove -y >/dev/null 2>&1 || true
apt-get clean

if tailscale status >/dev/null 2>&1; then
  TS_IP="$(tailscale ip -4 2>/dev/null | head -n1 || echo '?')"
  printf '  Tailscale activo. IPv4: %s\n' "${TS_IP}"
  tailscale status --peers=false || true
else
  if [[ -t 0 ]]; then
    echo "Iniciando sesión en Tailscale (con Tailscale SSH habilitado)..."
    tailscale up --ssh
  else
    echo "AVISO: Tailscale aún no está autenticado. Ejecuta:"
    echo "  sudo tailscale up --ssh"
  fi
fi

printf '\n--- Resumen ---\n'
printf '  tailscaled: %s\n' "$(systemctl is-active tailscaled 2>/dev/null || echo '?')"
printf '  Moonlight:  %s (lanzar con ~/Scripts/mac-monitor.sh o Fuzzel)\n' "${MOONLIGHT_BIN}"
printf '\nDesde tu Mac (con Tailscale activo):\n'
printf '  ssh tesla@aspire\n'
printf '  Monitor secundario: BetterDisplay (1366x768) + Sunshine (Mac) -> Moonlight (Aspire)\n'
