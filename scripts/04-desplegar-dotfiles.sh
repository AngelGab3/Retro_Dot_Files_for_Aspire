#!/usr/bin/env bash
# ---------------------------------------------------------------------------
# 04-desplegar-dotfiles.sh — Despliega Aspire Shell v2 (assets + Rust + Stow)
# Ejecutar como usuario normal (SIN sudo): ~/Aspire/scripts/04-desplegar-dotfiles.sh
# ---------------------------------------------------------------------------
set -euo pipefail

if [[ "${EUID}" -eq 0 ]]; then
  echo "ERROR: No ejecutes este script con sudo. Córrelo como tu usuario normal." >&2
  exit 1
fi

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_DIR="$(cd "${SCRIPT_DIR}/.." && pwd)"
DOTFILES_DIR="${REPO_DIR}/dotfiles"
BACKUP_DIR="${HOME}/.local/state/aspire-backup/$(date +%Y%m%d_%H%M%S)"
PACKAGES=(sway waybar swaync wlogout foot btop mpv zathura fish nvim fastfetch scripts)
RUST_BINS=(aspire-theme aspire-pomo aspire-osd aspire-wall aspire-doctor)

step() { printf '\n==> %s\n' "$1"; }

for req in stow cargo rustc; do
  if ! command -v "${req}" >/dev/null 2>&1; then
    echo "ERROR: Falta '${req}'. Ejecuta primero:" >&2
    echo "  sudo ~/Aspire/scripts/03-instalar-sway.sh" >&2
    echo "  sudo ~/Aspire/scripts/05-instalar-v2-deps.sh" >&2
    exit 1
  fi
done

step "[1/7] Creando directorios de usuario"
mkdir -p \
  "${HOME}/Pictures/wallpapers" \
  "${HOME}/Pictures/Screenshots" \
  "${HOME}/Notes" \
  "${HOME}/.cache/aspire-theme/icons" \
  "${HOME}/.cache/aspire-theme/thumbs" \
  "${HOME}/.local/bin" \
  "${HOME}/.local/share/aspire/icons" \
  "${HOME}/.local/share/fonts/NerdFonts" \
  "${HOME}/.local/state/aspire-backup" \
  "${HOME}/.config/btop/themes" \
  "${HOME}/.config/fuzzel" \
  "${HOME}/.config/gtk-3.0" \
  "${HOME}/.config/gtk-4.0"

step "[2/7] Instalando JetBrainsMono Nerd Font (si falta)"
if [[ ! -f "${HOME}/.local/share/fonts/NerdFonts/JetBrainsMonoNerdFont-Regular.ttf" ]]; then
  NF_TMP="$(mktemp -d)"
  NF_URL="https://github.com/ryanoasis/nerd-fonts/releases/latest/download/JetBrainsMono.tar.xz"
  echo "Descargando JetBrainsMono Nerd Font..."
  if curl -fL --retry 2 -o "${NF_TMP}/JetBrainsMono.tar.xz" "${NF_URL}"; then
    tar -xf "${NF_TMP}/JetBrainsMono.tar.xz" -C "${HOME}/.local/share/fonts/NerdFonts" \
      'JetBrainsMonoNerdFont-Regular.ttf' \
      'JetBrainsMonoNerdFont-Medium.ttf' \
      'JetBrainsMonoNerdFont-Bold.ttf' \
      'JetBrainsMonoNerdFont-Italic.ttf' 2>/dev/null \
      || tar -xf "${NF_TMP}/JetBrainsMono.tar.xz" -C "${HOME}/.local/share/fonts/NerdFonts" --wildcards '*JetBrainsMonoNerdFont-Regular.ttf' '*JetBrainsMonoNerdFont-Medium.ttf' '*JetBrainsMonoNerdFont-Bold.ttf' '*JetBrainsMonoNerdFont-Italic.ttf'
    fc-cache -f "${HOME}/.local/share/fonts" >/dev/null 2>&1 || true
    echo "JetBrainsMono Nerd Font instalada (4 pesos esenciales)."
  else
    echo "Aviso: no se pudo descargar JetBrainsMono Nerd Font (revisa conexión)."
  fi
  rm -rf "${NF_TMP}"
else
  echo "JetBrainsMono Nerd Font ya disponible."
fi

step "[3/7] Instalando wallpapers HD, mascota y set de iconos SVG"
# Respaldar los 3 wallpapers antiguos básicos (PIL) para no mezclarlos
for old_wp in 01-snes-night.png 02-gameboy-washi.png 03-kyoto-cafe.png; do
  if [[ -f "${HOME}/Pictures/wallpapers/${old_wp}" ]]; then
    mkdir -p "${BACKUP_DIR}/old-wallpapers"
    mv "${HOME}/Pictures/wallpapers/${old_wp}" "${BACKUP_DIR}/old-wallpapers/${old_wp}"
    echo "Respaldado wallpaper antiguo: ${old_wp}"
  fi
done
if [[ -d "${REPO_DIR}/assets/wallpapers" ]]; then
  cp -f "${REPO_DIR}/assets/wallpapers/"*.png "${HOME}/Pictures/wallpapers/"
fi
if [[ -f "${REPO_DIR}/assets/mascot/aspire-cat-fastfetch.png" ]]; then
  cp -f "${REPO_DIR}/assets/mascot/aspire-cat-fastfetch.png" "${HOME}/.local/share/aspire/"
fi
if [[ -d "${REPO_DIR}/assets/icons" ]]; then
  cp -f "${REPO_DIR}/assets/icons/"*.svg "${HOME}/.local/share/aspire/icons/"
fi

step "[4/7] Compilando suite nativa en Rust (release, 2 jobs para N4020)"
(
  cd "${REPO_DIR}/rust"
  CARGO_BUILD_JOBS=2 cargo build --release
)
for bin in "${RUST_BINS[@]}"; do
  install -m 755 "${REPO_DIR}/rust/target/release/${bin}" "${HOME}/.local/bin/${bin}"
done
echo "Binarios instalados en ~/.local/bin/: ${RUST_BINS[*]}"

step "[5/7] Respaldando conflictos y desplegando dotfiles con GNU Stow"
stow -D -d "${DOTFILES_DIR}" -t "${HOME}" "${PACKAGES[@]}" 2>/dev/null || true

backed_up=0
for pkg in "${PACKAGES[@]}"; do
  pkg_dir="${DOTFILES_DIR}/${pkg}"
  [[ -d "${pkg_dir}" ]] || continue
  while IFS= read -r -d '' src; do
    rel="${src#${pkg_dir}/}"
    dst="${HOME}/${rel}"
    if [[ "$(realpath -m "${src}")" == "$(realpath -m "${dst}")" ]]; then
      continue
    fi
    if [[ -e "${dst}" && ! -L "${dst}" ]]; then
      mkdir -p "$(dirname "${BACKUP_DIR}/${rel}")"
      mv "${dst}" "${BACKUP_DIR}/${rel}"
      echo "Respaldado: ~/${rel} -> ${BACKUP_DIR}/${rel}"
      backed_up=$((backed_up + 1))
    fi
  done < <(find "${pkg_dir}" -type f -print0)
done
if [[ "${backed_up}" -eq 0 ]]; then
  echo "Sin conflictos encontrados."
fi

stow -v -R --no-folding -d "${DOTFILES_DIR}" -t "${HOME}" "${PACKAGES[@]}"
chmod +x "${HOME}/Scripts/"* 2>/dev/null || true

step "[6/7] Generando tema inicial Cozy Kyoto Rain, miniaturas y lockscreen blur"
"${HOME}/.local/bin/aspire-wall" thumbs >/dev/null 2>&1 || true
"${HOME}/.local/bin/aspire-theme" apply cozy-night --no-reload
if [[ -f "${HOME}/Pictures/wallpapers/01-cozy-kyoto-rain.png" ]]; then
  "${HOME}/.local/bin/aspire-theme" render-lock "${HOME}/Pictures/wallpapers/01-cozy-kyoto-rain.png"
fi
if [[ ! -e "${HOME}/.config/fuzzel/fuzzel.ini" || -L "${HOME}/.config/fuzzel/fuzzel.ini" ]]; then
  ln -sf "${HOME}/.cache/aspire-theme/fuzzel.ini" "${HOME}/.config/fuzzel/fuzzel.ini"
fi

# Asegurar que ~/.local/bin esté en PATH para sesiones de login
export PATH="${HOME}/.local/bin:${PATH}"

step "[7/7] Verificando sintaxis de Sway y salud con aspire-doctor"
"${HOME}/.local/bin/aspire-doctor"

echo ""
echo "=== ¡Aspire Shell v2 listo! ==="
echo "Si estás dentro de Sway, recarga con Super+Shift+R (o cierra sesión y vuelve a entrar para iniciar SwayNC)."
echo "Atajos nuevos clave:"
echo "  Super + P         -> Centro de Control (SwayNC)"
echo "  Super + W         -> Selector visual de fondos con miniaturas"
echo "  Super + Shift + W -> Selector de temas (6 presets + OKLab Oscuro/Claro)"
echo "  Super + Shift + E -> Menú de energía gráfico (wlogout)"
