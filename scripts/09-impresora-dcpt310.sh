#!/usr/bin/env bash
# ---------------------------------------------------------------------------
# 09-impresora-dcpt310.sh — Brother DCP-T310 como impresora Wi-Fi AirPrint
# Equipo: Acer Aspire 1 (A114-32) | Debian 13 Trixie | Script idempotente
# Uso: sudo ~/Aspire/scripts/09-impresora-dcpt310.sh
# ---------------------------------------------------------------------------
set -euo pipefail
export PATH="/usr/sbin:/sbin:$PATH"

if [[ "${EUID}" -ne 0 ]]; then
  echo "ERROR: Ejecuta este script con sudo: sudo $0" >&2
  exit 1
fi

TARGET_USER="${SUDO_USER:-tesla}"
BROTHER_DEB_URL="https://download.brother.com/welcome/dlf103618/dcpt310pdrv-1.0.1-0.i386.deb"
BROTHER_PKG="dcpt310pdrv"

TMP_DIR=""
cleanup() {
  if [[ -n "${TMP_DIR}" && -d "${TMP_DIR}" ]]; then
    rm -rf "${TMP_DIR}"
  fi
}
trap cleanup EXIT

step() { printf '\n==> %s\n' "$1"; }

step "[1/5] Habilitando multiarch i386 e instalando dependencias CUPS + Avahi"
FOREIGN_ARCHS="$(dpkg --print-foreign-architectures || true)"
if ! grep -qx "i386" <<<"${FOREIGN_ARCHS}"; then
  dpkg --add-architecture i386
  echo "Arquitectura i386 habilitada."
else
  echo "Arquitectura i386 ya habilitada."
fi

apt-get update
apt-get install -y --no-install-recommends \
  libc6:i386 \
  cups \
  cups-client \
  cups-bsd \
  cups-filters \
  avahi-daemon \
  avahi-utils \
  libnss-mdns \
  curl

if id "${TARGET_USER}" >/dev/null 2>&1; then
  usermod -aG lpadmin,lp "${TARGET_USER}" || true
  echo "Usuario '${TARGET_USER}' añadido a grupos lpadmin y lp."
fi

step "[2/5] Instalando driver oficial Brother DCP-T310 (${BROTHER_PKG})"
PKG_STATUS="$(dpkg-query -W -f='${Status}' "${BROTHER_PKG}" 2>/dev/null || true)"
if [[ "${PKG_STATUS}" == "install ok installed" ]]; then
  echo "${BROTHER_PKG} ya está instalado."
else
  TMP_DIR="$(mktemp -d)"
  DEB_PATH="${TMP_DIR}/dcpt310pdrv-1.0.1-0.i386.deb"
  echo "Descargando ${BROTHER_DEB_URL}..."
  curl -fL --retry 3 -o "${DEB_PATH}" "${BROTHER_DEB_URL}"
  dpkg -i "${DEB_PATH}" || true
  apt-get install -f -y --no-install-recommends
  PKG_STATUS="$(dpkg-query -W -f='${Status}' "${BROTHER_PKG}" 2>/dev/null || true)"
  if [[ "${PKG_STATUS}" != "install ok installed" ]]; then
    echo "ERROR: ${BROTHER_PKG} no quedó instalado correctamente (estado: ${PKG_STATUS})." >&2
    exit 1
  fi
  echo "${BROTHER_PKG} instalado correctamente."
fi

step "[3/5] Configurando CUPS para impresión en red LAN, Tailscale y AirPrint (mDNS)"
CUPSD_CONF="/etc/cups/cupsd.conf"
if [[ ! -f "${CUPSD_CONF}.aspire.bak" ]]; then
  cp -a "${CUPSD_CONF}" "${CUPSD_CONF}.aspire.bak"
  echo "Respaldo guardado en ${CUPSD_CONF}.aspire.bak."
fi

python3 - <<'PY'
import re
from pathlib import Path

conf_path = Path("/etc/cups/cupsd.conf")
text = conf_path.read_text(encoding="utf-8")
lines = text.splitlines()

# 1. Cambiar Listen localhost:631 -> Port 631 (conservando Listen /run/cups/cups.sock)
new_lines = []
has_port_631 = False
for line in lines:
    if re.match(r"^\s*Listen\s+localhost:631\s*$", line, re.IGNORECASE):
        if not has_port_631:
            new_lines.append("Port 631")
            has_port_631 = True
    elif re.match(r"^\s*Port\s+631\s*$", line, re.IGNORECASE):
        if not has_port_631:
            new_lines.append("Port 631")
            has_port_631 = True
    else:
        new_lines.append(line)

if not has_port_631:
    inserted = False
    rebuilt = []
    for line in new_lines:
        if not inserted and re.match(r"^\s*Listen\s+/run/cups/cups\.sock\s*$", line):
            rebuilt.append("Port 631")
            inserted = True
        rebuilt.append(line)
    if not inserted:
        rebuilt.insert(0, "Port 631")
    new_lines = rebuilt

# 2. Directivas globales requeridas para LAN + AirPrint persistente
directives = {
    "ServerAlias": "*",
    "Browsing": "Yes",
    "BrowseLocalProtocols": "dnssd",
    "DefaultShared": "Yes",
    "IdleExitTimeout": "0",
    "ErrorPolicy": "retry-job",
}

seen = set()
updated = []
in_block = False
for line in new_lines:
    stripped = line.strip()
    if stripped.startswith("<") and not stripped.startswith("</"):
        in_block = True
    elif stripped.startswith("</"):
        in_block = False

    matched_key = None
    if not in_block:
        for key in directives:
            if re.match(rf"^\s*{re.escape(key)}\b", line, re.IGNORECASE):
                matched_key = key
                break

    if matched_key is not None:
        if matched_key not in seen:
            updated.append(f"{matched_key} {directives[matched_key]}")
            seen.add(matched_key)
    else:
        updated.append(line)

missing = [f"{k} {v}" for k, v in directives.items() if k not in seen]
if missing:
    insert_at = 0
    for idx, line in enumerate(updated):
        if line.strip().startswith("<"):
            insert_at = idx
            break
    updated = updated[:insert_at] + missing + [""] + updated[insert_at:]

# 3. Asegurar Allow @LOCAL (y 100.64.0.0/10 de Tailscale en /)
location_allows = {
    "/": ["@LOCAL", "100.64.0.0/10"],
    "/admin": ["@LOCAL"],
    "/admin/conf": ["@LOCAL"],
}
final_lines = []
current_loc = None
seen_allows = set()

for line in updated:
    m_open = re.match(r"^\s*<Location\s+([^>\s]+)\s*>\s*$", line, re.IGNORECASE)
    m_close = re.match(r"^\s*</Location>\s*$", line, re.IGNORECASE)

    if m_open:
        current_loc = m_open.group(1)
        seen_allows = set()
        final_lines.append(line)
        continue

    if current_loc in location_allows:
        m_allow = re.match(r"^\s*Allow\s+(\S+)\s*$", line, re.IGNORECASE)
        if m_allow:
            seen_allows.add(m_allow.group(1).upper())
        if m_close:
            for allow_target in location_allows[current_loc]:
                if allow_target.upper() not in seen_allows:
                    final_lines.append(f"  Allow {allow_target}")
            current_loc = None
            seen_allows = set()
            final_lines.append(line)
            continue

    final_lines.append(line)

conf_path.write_text("\n".join(final_lines) + "\n", encoding="utf-8")
PY

echo "Validando sintaxis de ${CUPSD_CONF}..."
cupsd -t -c "${CUPSD_CONF}"

systemctl enable --now avahi-daemon.service cups.service
systemctl restart cups.service avahi-daemon.service

step "[4/5] Instalando auto-enlace hotplug USB (udev + systemd + TLP)"
cat > /usr/local/sbin/aspire-printer-sync <<'EOF'
#!/usr/bin/env bash
# ---------------------------------------------------------------------------
# aspire-printer-sync — Enlaza y habilita Brother DCP-T310 al conectar por USB
# ---------------------------------------------------------------------------
set -euo pipefail
export PATH="/usr/sbin:/sbin:/usr/bin:/bin"

QUEUE="DCPT310"
FAST_QUEUE="DCPT310_Rapida"
USB_URI=""

for _ in 1 2 3 4 5 6; do
  USB_URI="$(lpinfo -v 2>/dev/null | awk '/usb:\/\/Brother\/DCP-T310/ {print $2; exit}' || true)"
  if [[ -z "${USB_URI}" ]]; then
    USB_URI="$(lpinfo -v 2>/dev/null | awk '/usb:\/\/Brother\// {print $2; exit}' || true)"
  fi
  if [[ -n "${USB_URI}" ]]; then
    break
  fi
  sleep 1
done

PPD_FLAG="-P"
PPD_VAL="/usr/share/cups/model/Brother/brother_dcpt310_printer_en.ppd"
if [[ ! -f "${PPD_VAL}" ]]; then
  PPD_FLAG="-m"
  PPD_VAL="$(lpinfo -m 2>/dev/null | awk '/dcpt310/ {print $1; exit}' || true)"
fi

if [[ -n "${USB_URI}" ]]; then
  if [[ -z "${PPD_VAL}" ]]; then
    echo "ERROR: Impresora detectada (${USB_URI}) pero no se encontró PPD para DCP-T310." >&2
    exit 1
  fi
  echo "Impresora Brother detectada: ${USB_URI}"
  lpadmin -p "${QUEUE}" -E -v "${USB_URI}" "${PPD_FLAG}" "${PPD_VAL}" \
    -D "Brother DCP-T310" \
    -L "Aspire Wi-Fi" \
    -o printer-is-shared=true \
    -o printer-error-policy=retry-job \
    -o BRResolution=PlainNormal \
    -o BRMonoColor=Color
  lpadmin -p "${FAST_QUEUE}" -E -v "${USB_URI}" "${PPD_FLAG}" "${PPD_VAL}" \
    -D "Brother DCP-T310 Rápida (B/N)" \
    -L "Aspire Wi-Fi" \
    -o printer-is-shared=true \
    -o printer-error-policy=retry-job \
    -o BRResolution=PlainFast \
    -o BRMonoColor=Mono
  DEFAULT_LINE="$(lpstat -d 2>/dev/null || true)"
  if ! grep -q ": " <<<"${DEFAULT_LINE}"; then
    lpadmin -d "${QUEUE}" || true
  fi
  cupsenable "${QUEUE}" "${FAST_QUEUE}" || true
  cupsaccept "${QUEUE}" "${FAST_QUEUE}" || true
  echo "Colas '${QUEUE}' y '${FAST_QUEUE}' vinculadas, compartidas y habilitadas."
else
  for q in "${QUEUE}" "${FAST_QUEUE}"; do
    if lpstat -p "${q}" >/dev/null 2>&1; then
      lpadmin -p "${q}" \
        -o printer-is-shared=true \
        -o printer-error-policy=retry-job || true
      cupsenable "${q}" || true
      cupsaccept "${q}" || true
    fi
  done
  echo "Brother DCP-T310 no está conectada por USB aún. Al conectar el cable USB, udev sincronizará '${QUEUE}' y '${FAST_QUEUE}' automáticamente."
fi
EOF
chmod 755 /usr/local/sbin/aspire-printer-sync

cat > /etc/systemd/system/aspire-printer-sync.service <<'EOF'
[Unit]
Description=Sincronizar y compartir impresora USB Brother DCP-T310 en CUPS
After=cups.service
Requires=cups.service

[Service]
Type=oneshot
ExecStart=/usr/local/sbin/aspire-printer-sync
EOF

cat > /etc/udev/rules.d/99-brother-dcpt310.rules <<'EOF'
# Brother (idVendor 04f9): desactivar USB autosuspend y auto-sincronizar cola CUPS al conectar
ACTION=="add|change", SUBSYSTEM=="usb", ATTR{idVendor}=="04f9", TEST=="power/control", ATTR{power/control}="on"
ACTION=="add", SUBSYSTEM=="usb", ENV{DEVTYPE}=="usb_device", ATTR{idVendor}=="04f9", TAG+="systemd", ENV{SYSTEMD_WANTS}="aspire-printer-sync.service"
EOF

mkdir -p /etc/tlp.d
cat > /etc/tlp.d/98-aspire-printer-usb.conf <<'EOF'
# Evitar que TLP suspenda impresoras USB conectadas a la Aspire
USB_EXCLUDE_PRINTER=1
EOF

if command -v tlp >/dev/null 2>&1; then
  tlp start >/dev/null 2>&1 || true
fi

systemctl daemon-reload
udevadm control --reload-rules

step "[5/5] Sincronizando cola y verificando publicación AirPrint"
/usr/local/sbin/aspire-printer-sync

apt-get autoremove -y >/dev/null 2>&1 || true
apt-get clean

printf '\n--- Estado de CUPS ---\n'
lpstat -p -d -v 2>&1 || true
printf '\n--- Anuncios mDNS (_ipp._tcp) ---\n'
timeout 3 avahi-browse -rt _ipp._tcp 2>/dev/null || echo "(Sin anuncios aún; conecta la DCP-T310 por USB para publicar la cola)"
printf '\n--- Interfaz web de CUPS ---\n'
printf '  http://Aspire.local:631\n'
printf '\nListo. La Brother DCP-T310 quedará publicada por AirPrint en LAN y accesible vía Tailscale (100.64.0.0/10).\n'
