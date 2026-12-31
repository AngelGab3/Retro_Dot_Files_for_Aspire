<div align="center">
  <img src="assets/mascot/aspire-cat-fastfetch.png" alt="Aspire Shell Mascot" width="110">
  <h1>Aspire Shell v2</h1>
  <p><strong>Rice moderno + cozy para Wayland (Sway + Waybar + SwayNC + wlogout + suite nativa en Rust)</strong><br>
  Diseñado y optimizado específicamente para una <strong>Acer Aspire 1 (A114-32)</strong> con Intel Celeron N4020, 4 GB RAM y 64 GB eMMC en <strong>Debian 13 Stable (Trixie)</strong>.</p>

  <p>
    <img src="https://img.shields.io/badge/Debian-13%20Trixie-A81D33?style=for-the-badge&logo=debian&logoColor=white" alt="Debian 13">
    <img src="https://img.shields.io/badge/WM-Sway%201.10-161824?style=for-the-badge&logo=wayland&logoColor=e87a90" alt="Sway Wayland">
    <img src="https://img.shields.io/badge/Suite-Rust%201.85-e5a657?style=for-the-badge&logo=rust&logoColor=161824" alt="Rust Suite">
    <img src="https://img.shields.io/badge/RAM%20en%20vivo-~974%20MiB-7ec49c?style=for-the-badge" alt="RAM">
    <img src="https://img.shields.io/badge/Disco%20usado-5.4%20GB%20%2F%2056%20GB-7fb4e8?style=for-the-badge" alt="Disk">
  </p>

  <img src="assets/screenshots/hero-cozy-night.png" alt="Aspire Shell v2 Hero Shot" width="100%">
</div>

---

## Filosofía y hardware objetivo

El objetivo de **Aspire Shell v2** es conseguir una estética cuidada —cápsulas flotantes translúcidas, paletas adaptativas oscuras y claras, Centro de Control moderno, fondos HD curados y una mascota cozy— **sin sacrificar fluidez ni batería** en hardware modesto (`Celeron N4020`, `2 núcleos`, `UHD 600`, `4 GB RAM`, `64 GB eMMC`).

Para lograrlo:
- **Cero blur en tiempo real en GPU:** el lockscreen (`swaylock`) usa una imagen pre-difuminada en caché (`lockscreen.png`, 695 KB) generada una sola vez por `aspire-theme`.
- **Cero polling en Python/Bash:** el Pomodoro y el indicador de Modo Lectura corren como streams persistentes nativos en Rust (`~2.1 MiB RSS` cada uno).
- **100% paquetes nativos `.deb`:** sin Snaps ni runtimes pesados.

### Consumo real medido en la Acer (`aspire-doctor`)

| Componente | Rol | RSS medido |
| --- | --- | ---: |
| `sway` | Compositor Wayland | `94.2 MiB` |
| `waybar` | Dock flotante inferior en cápsulas | `60.4 MiB` |
| `swaync` | Centro de Control (sliders, MPRIS, DND, rejilla 4×2) | `42.7 MiB` |
| `swaybg` | Wallpaper `1920x1080` | `8.0 MiB` |
| `aspire-pomo` | Stream Pomodoro + Focus Mode (Rust) | `2.1 MiB` |
| `aspire-osd` | Stream Modo Lectura + OSD síncrono (Rust) | `2.1 MiB` |
| **Total sesión** | **RAM total en uso / Disco `/` ocupado** | **`974 MiB` / `5.4 GB`** |

*(Quedan `~2.7 GiB` de RAM y `47 GB` de disco eMMC libres. ZRAM `zstd` de `2.2G` activo.)*

---

## Galería visual

### Centro de Control (SwayNC) y Menú de Energía (`wlogout`)

<table align="center">
  <tr>
    <td width="50%" align="center">
      <img src="assets/screenshots/control-center-swaync.png" alt="SwayNC Control Center"><br>
      <sub><b>SwayNC (<code>Super + P</code>)</b> — DND, sliders de volumen/brillo, MPRIS, rejilla 4×2 e historial</sub>
    </td>
    <td width="50%" align="center">
      <img src="assets/screenshots/power-wlogout.png" alt="wlogout power menu"><br>
      <sub><b>wlogout (<code>Super + Shift + E</code>)</b> — Iconos SVG personalizados teñidos por el tema activo</sub>
    </td>
  </tr>
</table>

### Temas adaptativos en vivo

Un solo comando (`aspire-theme`) sincroniza **Sway, Waybar, SwayNC, wlogout (+ SVGs teñidos), Fuzzel, Foot, Swaylock, btop, Zathura, Neovim y GTK 3/4**:

<table align="center">
  <tr>
    <td width="33.3%" align="center">
      <img src="assets/screenshots/theme-washi-day.png" alt="Washi Morning Zen"><br>
      <sub><b>Washi Morning Zen</b> (Modo Claro)</sub>
    </td>
    <td width="33.3%" align="center">
      <img src="assets/screenshots/theme-pixel-twilight.png" alt="Pixel Starry Shrine"><br>
      <sub><b>Pixel Starry Shrine</b> (Pixel-art AAA)</sub>
    </td>
    <td width="33.3%" align="center">
      <img src="assets/screenshots/theme-sequoia-slate.png" alt="Sequoia Mist Night"><br>
      <sub><b>Sequoia Mist Night</b> (Minimalismo)</sub>
    </td>
  </tr>
</table>

### Colección de 6 wallpapers HD (`1920x1080`)

Todos incluidos en [`assets/wallpapers/`](assets/wallpapers/) junto con sus temas pareados y extracción dinámica **OKLab** (`dynamic-dark` / `dynamic-light`):

| Wallpaper | Tema | Estilo |
| --- | --- | --- |
| [`01-cozy-kyoto-rain.png`](assets/wallpapers/01-cozy-kyoto-rain.png) | `cozy-night` | Ilustración japonesa nocturna bajo lluvia |
| [`02-golden-study-room.png`](assets/wallpapers/02-golden-study-room.png) | `golden-study` | Estudio cálido de madera al atardecer |
| [`03-sequoia-mist-night.png`](assets/wallpapers/03-sequoia-mist-night.png) | `sequoia-slate` | Paisaje alpino minimalista (también usado en LightDM) |
| [`04-washi-morning-zen.png`](assets/wallpapers/04-washi-morning-zen.png) | `washi-day` | Paisaje sumi-e claro para modo día |
| [`05-pixel-starry-shrine.png`](assets/wallpapers/05-pixel-starry-shrine.png) | `pixel-twilight` | Pixel-art cinematográfico: santuario estrellado |
| [`06-pixel-lofi-terrace.png`](assets/wallpapers/06-pixel-lofi-terrace.png) | `sakura-dusk` | Pixel-art cinematográfico: terraza con gato al atardecer |

---

## Suite nativa modular en Rust (`rust/`)

Workspace Cargo en `edition = "2021"` con **`resolver = "3"`** (MSRV-aware para `rustc 1.85.1` de Debian 13, 100% pure-Rust sin bindings C, perfil `opt-level = "z"`, `lto = "thin"`, `strip = true`):

| Binario | Tamaño | Responsabilidad |
| --- | ---: | --- |
| `aspire-theme` | `1.5 MB` | 6 paletas curadas + extracción **OKLab** (k-means ligero) oscura/clara, sincronización de 12 configs/apps, tintado de SVGs y pre-renderizado difuminado de `lockscreen.png`. |
| `aspire-wall` | `1.5 MB` | Rotación, caché de miniaturas `128x128` y selector visual de wallpapers en `fuzzel`. |
| `aspire-pomo` | `530 KB` | Pomodoro + Focus Mode (DND en SwayNC) en stream JSON persistente (`watch`) para Waybar. |
| `aspire-doctor` | `502 KB` | Chequeo instantáneo de RAM, ZRAM, eMMC, TRIM, VA-API, TLP, binarios Rust, RSS en vivo, Stow y sintaxis Sway. |
| `aspire-osd` | `498 KB` | Volumen/brillo con barra de progreso nativa en SwayNC + Modo Lectura (`gammastep 3600K` + perfil papel e-ink en Zathura). |

Todo comparte el crate `aspire-core` (`paths`, `palette`, `util`).

---

## Estructura del repositorio

```text
Retro_Dot_Files_for_Aspire/
├── assets/
│   ├── screenshots/             # Capturas reales de la Acer (hero, SwayNC, wlogout, temas)
│   ├── wallpapers/              # 6 fondos HD 1920x1080 PNG
│   ├── mascot/                  # aspire-cat-fastfetch.png (Sixel en Fastfetch y LightDM)
│   └── icons/                   # 13 iconos SVG vectoriales teñibles dinámicamente
├── rust/                        # Workspace Cargo (edition 2021, resolver = "3")
│   ├── Cargo.toml
│   ├── Cargo.lock               # Lockfile reproducible compatible con rustc 1.85.1
│   └── crates/
│       ├── aspire-core/
│       ├── aspire-theme/
│       ├── aspire-pomo/
│       ├── aspire-osd/
│       ├── aspire-wall/
│       └── aspire-doctor/
├── scripts/
│   ├── 00-diagnostico.sh        # Inspección inicial de solo lectura
│   ├── 01-optimizar-n4020.sh    # ZRAM, sysctl, TRIM, noatime, journald, TLP, VA-API
│   ├── 02-reclamar-swap-lvm.sh  # Recupera swap LVM hacia /
│   ├── 03-instalar-sway.sh      # Instala Sway + Waybar + herramientas base .deb
│   ├── 04-desplegar-dotfiles.sh # Nerd Font (4 pesos) + assets + cargo build + Stow
│   ├── 05-instalar-v2-deps.sh   # SwayNC, wlogout, Papirus, Rust, Fastfetch, fuentes UI
│   ├── 06-estilizar-lightdm.sh  # LightDM con fondo Sequoia, Papirus-Dark y gato cozy
│   ├── 07-blindar-ssh-wifi.sh   # Estabilidad SSH y desactivación power-save Wi-Fi
│   ├── 08-sistema-energia-luks.sh # Polkit energía, tapa sin suspender y LUKS TPM 2.0 (clevis)
│   ├── 09-impresora-dcpt310.sh  # Brother DCP-T310 vía CUPS + Avahi (LAN/Tailscale AirPrint)
│   ├── 10-acceso-remoto-y-monitor.sh # Tailscale headless + Moonlight VA-API (monitor Mac)
│   └── 11-wifi-24ghz.sh         # Cambio seguro a Wi-Fi 2.4 GHz (mayor alcance/estabilidad)
└── dotfiles/                    # Paquetes modulares GNU Stow (--no-folding)
    ├── sway/                    # Compositor (latam, gestos, atajos v2)
    ├── waybar/                  # Dock flotante inferior en cápsulas redondeadas
    ├── swaync/                  # Centro de Control y OSD
    ├── wlogout/                 # Menú de energía gráfico
    ├── foot/                    # Terminal Wayland ultraligera
    ├── fish/                    # Shell con prompt Nerd Font y alias
    ├── fastfetch/               # Resumen del sistema con logo Sixel del gato cozy
    ├── nvim/                    # Neovim minimalista (kanagawa-wave/lotus automático)
    ├── zathura/                 # Lector PDF con paleta dinámica y modo papel e-ink
    ├── mpv/                     # Reproductor con VA-API (sin AV1)
    ├── btop/                    # Monitor ligero con esquinas redondeadas y braille
    └── scripts/                 # Wrappers ligeros en ~/Scripts/ + clipboard/screenshot/notes
```

---

## Instalación

### Desde la propia Acer (Debian 13)

```bash
git clone https://github.com/AngelGab3/Retro_Dot_Files_for_Aspire.git ~/Aspire
cd ~/Aspire

# 1. Optimizaciones base (solo en instalación fresca)
sudo ./scripts/01-optimizar-n4020.sh

# 2. Sway + utilidades Wayland base (.deb)
sudo ./scripts/03-instalar-sway.sh

# 3. Dependencias Aspire Shell v2 (SwayNC, wlogout, Papirus, Rust, Fastfetch)
sudo ./scripts/05-instalar-v2-deps.sh

# 4. Nerd Font (4 pesos, ~9.9 MB), assets, compilación Rust y GNU Stow
./scripts/04-desplegar-dotfiles.sh

# 5. (Opcional) Estilizar pantalla de login LightDM
sudo ./scripts/06-estilizar-lightdm.sh
```

### Despliegue remoto por SSH (desde macOS u otro equipo)

```bash
rsync -av --exclude='.DS_Store' --exclude='rust/target' \
  ./ tesla@192.168.100.54:~/Aspire/

ssh -t tesla@192.168.100.54 'sudo ~/Aspire/scripts/05-instalar-v2-deps.sh && sudo ~/Aspire/scripts/06-estilizar-lightdm.sh'
ssh -t tesla@192.168.100.54 '~/Aspire/scripts/04-desplegar-dotfiles.sh'
```

---

## Atajos principales

| Atajo | Acción |
| --- | --- |
| `Super + Enter` / `Q` | Abrir terminal (`foot` + `fish`) |
| `Super + Space` | Lanzador de aplicaciones (`fuzzel` con iconos Papirus) |
| `Super + P` | Centro de Control (`SwayNC`: sliders, MPRIS, DND, rejilla 4×2) |
| `Super + /` | Libro buscable de atajos |
| `Super + H/J/K/L` (`+ Shift`) | Mover foco (o ventana) al estilo Vim |
| `Super + 1..0` (`+ Shift`) | Cambiar (o enviar ventana) a workspace 1..10 |
| `Super + C` / `F` / `S` | Cerrar / Pantalla completa / Flotar y centrar |
| `Super + R` | Modo redimensionar (`h/j/k/l`, `Esc` salir) |
| `Super + W` | Selector visual de wallpapers (con miniaturas `128x128`) |
| `Super + Alt + W` | Rotar wallpaper rápidamente |
| `Super + Shift + W` | Selector de tema (6 presets + OKLab Oscuro/Claro) |
| `Super + D` | Modo Lectura (`3600K` + papel e-ink en Zathura) |
| `Super + Z` | Focus Mode (DND en SwayNC + Pomodoro nativo en Rust) |
| `Super + N` | Quick Note flotante (`~/Notes/quick-notes.md`) |
| `Super + V` | Historial de portapapeles |
| `Print` / `Super + Shift + S` | Captura pantalla completa / región (guardar + copiar) |
| `Super + Escape` | Bloquear pantalla (`swaylock` con blur pre-renderizado) |
| `Super + Shift + E` | Menú de energía gráfico (`wlogout`) |
| `Super + Shift + R` | Recargar configuración de Sway |
| `Touchpad 3 dedos izq/der` | Cambiar entre workspaces |

---

## Notas de hardware y recuperación (`A114-32`)

- **BIOS/UEFI InsydeH2O:** `F2` entra al BIOS, `F12` abre el Boot Menu (tras habilitar `F12 Boot Menu`). Desactivar `Secure Boot` requiere `Set Supervisor Password`. Si tras instalar Debian sale `No Bootable Device`: `Security` → `Select an UEFI file as trusted for executing` → `EFI/debian/grubx64.efi`.
- **Almacenamiento LUKS + LVM:** partición única `/` (`56.32 GiB`, `noatime`, `fstrim.timer`), `swap_1` reclamado, `RESUME=none`, ZRAM `zstd` (`2.2G`, prioridad 100).
- **Video Intel UHD 600:** aceleración VA-API iHD verificada para `H.264`, `HEVC` y `VP9` (sin `AV1`, bloqueado en Firefox ESR).
- **Wi-Fi `ath10k` + TLP:** `/etc/tlp.d/99-aspire-wifi.conf` (`WIFI_PWR_ON_AC=off`, `WIFI_PWR_ON_BAT=off`) evita caídas de SSH/ARP en batería.
- **Validación headless por SSH:** `WLR_BACKENDS=headless sway -C -c ~/.config/sway/config` (ya integrado en `aspire-doctor`).
- **Tapa cerrada sin suspender y energía confiable:** `08-sistema-energia-luks.sh` configura `/etc/systemd/logind.conf.d/99-aspire-lid.conf` (`HandleLidSwitch*=ignore`, recargado vía `SIGHUP`), una regla Polkit para apagar/reiniciar/suspender sin bloqueos por inhibidores, y en Sway `bindswitch` apaga solo `eDP-1` al cerrar la tapa. Los botones de `wlogout` delegan en `~/Scripts/power-action.sh` y se lanzan desde `~/Scripts/power-menu.sh` cerrando SwayNC primero.
- **Auto-desbloqueo LUKS con TPM 2.0 (`clevis-tpm2`):** `08-sistema-energia-luks.sh` retira `dropbear-initramfs` (no práctico sin Ethernet) y vincula la partición `crypto_LUKS` al chip TPM 2.0 interno (`/dev/tpmrm0`, PCR `sha256: 0,1,7`). Tu contraseña LUKS original sigue activa como respaldo.
- **Impresora Wi-Fi AirPrint (Brother DCP-T310):** `09-impresora-dcpt310.sh` habilita multiarch `i386`, instala el driver oficial `dcpt310pdrv`, configura CUPS/Avahi para red local y Tailscale (`Port 631`, `IdleExitTimeout 0`, `Allow @LOCAL`, `Allow 100.64.0.0/10`) y registra una regla `udev` + `aspire-printer-sync` que desactiva el autosuspend USB (`USB_EXCLUDE_PRINTER=1`) y auto-vincula/habilita las colas **`DCPT310`** (Normal + Color) y **`DCPT310_Rapida`** (Borrador + B/N) cada vez que conectas o reconectas la impresora. Interfaz web: `http://Aspire.local:631`.
- **Acceso remoto P2P y monitor secundario Mac:** `10-acceso-remoto-y-monitor.sh` instala **Tailscale** en modo headless (`tailscaled`, WireGuard P2P que atraviesa CGNAT) y **Moonlight-Qt** (`~/Scripts/mac-monitor.sh`) con decodificación VA-API (`iHD`) sobre Wayland para recibir una pantalla virtual `1366×768` desde Mac (`BetterDisplay` + `Sunshine`).

---

## Inspiración y créditos

Este setup combina ideas de:
- [JohnOberhauser/OkShell](https://github.com/JohnOberhauser/OkShell) — lenguaje visual limpio y arquitectura modular en Rust.
- [chiezuru/pinxie](https://github.com/chiezuru/pinxie) — personalidad cozy y mascota compañera en el escritorio.
- [AngelGab3/macos-dotfiles](https://github.com/AngelGab3/macos-dotfiles) — dock flotante inferior, suites nativas en Rust y modo lectura.
- [RoshTzsche/dotfiles](https://github.com/RoshTzsche/dotfiles) — enfoque en rendimiento puro y paletas adaptativas al wallpaper.
