<p align="center">
  <a href="https://snipebrowser.com/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="docs/brand/snipe-logo-white.svg">
      <img alt="SnipeHub" src="docs/brand/snipe-logo.svg" width="200">
    </picture>
  </a>
</p>

<p align="center">
  <img src="assets/app-icon/hicolor/256x256/apps/com.snipebrowser.snipe-hub.png" width="128" height="128" alt="SnipeHub icon: a blue stylised letter A">
</p>

<h1 align="center">SnipeHub</h1>

<p align="center">
  <b>One place to install, update and open every app in the SnipeCreate family, rebuilt in pure Rust.</b><br>
  PhotoCraft, LightCraft, FilmCraft, DesignCraft, VectorCraft, PdfCraft, EffectCraft, AniCraft, WordCraft,<br>
  DeckCraft, GridCraft, CADCraft, SoundCraft, FigCraft, Snipe Anything, TextureCraft, MaterialCraft and the community apps SolidCraft, MailCraft and NoteCraft: the right build for your computer, kept up to date.
</p>

<p align="center">
  <img alt="100% Rust" src="https://img.shields.io/badge/100%25-Rust-b7410e?style=flat-square&logo=rust">
  <img alt="macOS · Windows · Linux · FreeBSD · Web" src="https://img.shields.io/badge/macOS%20%C2%B7%20Windows%20%C2%B7%20Linux%20%C2%B7%20FreeBSD%20%C2%B7%20Web-native-26282e?style=flat-square">
  <img alt="License: MIT OR Apache-2.0" src="https://img.shields.io/badge/license-MIT%20%2F%20Apache--2.0-3a3a3a?style=flat-square">
  <img alt="Status: early alpha" src="https://img.shields.io/badge/status-early%20alpha-d69e2e?style=flat-square">
  <br>
  <a href="https://github.com/steve12345585/snipehub"><img alt="Scanned by SonarCloud" src="https://img.shields.io/badge/Scanned_by-SonarCloud-4b9fd5?style=flat-square&logo=sonarqubecloud&logoColor=white"></a>
  <a href="https://coderabbit.ai"><img alt="Reviewed by CodeRabbit" src="https://img.shields.io/coderabbit/prs/github/steve12345585/snipehub?style=flat-square&label=Reviewed%20by%20CodeRabbit&logo=coderabbit"></a>
</p>

<p align="center">
  <a href="https://discord.gg/snipe"><img alt="Join the SnipeHub community on Discord" src="https://img.shields.io/badge/Join%20us%20on%20Discord-5865F2?style=for-the-badge&logo=discord&logoColor=white" height="40"></a>
</p>

<p align="center">
  <a href="https://github.com/steve12345585/snipehub/releases/latest"><b>Download SnipeHub</b></a> ·
  <a href="https://snipebrowser.com/">SnipeHub</a> ·
  <a href="https://snipebrowser.com/apps">The SnipeCreate family</a>
</p>

> [!NOTE]
> **SnipeHub is a community of artists from all walks of life.** Painters, photographers,
> filmmakers, illustrators, designers, animators, hobbyists, and people who picked up a pencil
> last week. If you make things, you're one of us. **[Come say hi on Discord](https://discord.gg/snipe).**

<p align="center">
  <a href="#what-it-does">What it does</a> ·
  <a href="#features">Features</a> ·
  <a href="#downloads">Downloads</a> ·
  <a href="#build-from-source">Build from source</a> ·
  <a href="#the-craft-app-suite">SnipeCreate family</a> ·
  <a href="https://discord.gg/snipe">Discord</a>
</p>

<p align="center">
  <img src="docs/screenshots/snipe-hub-design-grid-dark.png" alt="Design mock-up of SnipeHub in dark mode: installed and available apps as cards in a grid, each with its icon, description, publisher, version and an Open, Update or Install button" width="900">
</p>
<p align="center">
  <img src="docs/screenshots/snipe-hub-design-list-light.png" alt="Design mock-up of SnipeHub in light mode: the same apps in a table with columns for description, publisher, version and actions" width="900"><br>
  <sub>Design mock-ups of the grid and list views. The current build doesn't match them yet.</sub>
</p>

## What it does

The Craft apps each ship their own builds for every platform. SnipeHub saves you from
hunting through a dozen release pages: it lists every app in the suite, shows which ones you have
and which version, installs the right build for your operating system and processor, and tells
you when an update is out. It is a small native app that can sit in your menu bar or system tray.

## Features

<table>
  <tr>
    <td width="33%" valign="top">
      <h3>📦 Install in one click</h3>
      Picks the right download for your OS and CPU (DMG, MSI, AppImage, .deb, .rpm and more), checks it against the release's SHA-256 checksums and installs it.
    </td>
    <td width="33%" valign="top">
      <h3>🔄 Stay up to date</h3>
      Checks each app's GitHub releases and updates the ones you have. A notification tells you when there's something new.
    </td>
    <td width="33%" valign="top">
      <h3>🧭 Always at hand</h3>
      Opens any Craft app from one window, or from the tray and menu-bar icon. Native egui, no Electron, no web view.
    </td>
  </tr>
</table>

The **Fonts** page is Craft Font Manager: browse the Google Fonts and Noto collections (and index
URLs you add), preview families in their own faces, and install them into the font store every Craft
app reads. Font files download only after you allow font downloads in Settings or confirm an
install. Previews come from a font preview server; Settings can change the server or turn previews
off.

The desktop Extensions page browses public projects on craft.ing. Open a listing to see the publisher’s project page.
The browser build offers the app catalog, platform downloads and a link to craft.ing. The Fonts library runs on desktop.

## Interface languages

The interface is in English, Bosnian (Bosanski), Brazilian Portuguese (Português (Brasil)), Czech
(Čeština), French (Français), Georgian (ქართული), German (Deutsch), Hungarian (Magyar), Japanese
(日本語), Polish (Polski), Russian (Русский), Simplified Chinese (简体中文), Traditional Chinese
(繁體中文), Spanish (Español) or Ukrainian (Українська). **Auto**, the default, follows the system or
browser language; **Settings → Language** picks one and switches at once, and the choice is kept
between runs. Bosnian locales (`bs`, `bs-BA`, `bs_BA.UTF-8`…) select Bosnian, Czech ones (`cs-CZ`,
`cs_CZ.UTF-8`…) Czech, Georgian ones (`ka`, `ka-GE`, `ka_GE.UTF-8`…) Georgian, German ones (`de-DE`,
`de-AT`, `de-CH`, `de_DE.UTF-8`…) German, French ones (`fr-FR`, `fr-CA`…) French, Hungarian ones
(`hu`, `hu-HU`, `hu_HU.UTF-8`…) Hungarian, Japanese ones (`ja`, `ja-JP`, `ja_JP.UTF-8`…) Japanese,
Polish ones (`pl`, `pl-PL`, `pl_PL.UTF-8`) Polish, Ukrainian ones (`uk`, `uk-UA`, `uk_UA.UTF-8`…)
Ukrainian, Spanish ones (`es-ES`, `es-MX`, `es-419`…) Spanish, and Portuguese ones (`pt-BR`, and
`pt-PT` too, for now) Brazilian Portuguese. Simplified Chinese locales (`zh-CN`, `zh-SG`, `zh-Hans`,
and POSIX forms such as `zh_CN.UTF-8`) select Simplified Chinese; Traditional Chinese ones (`zh-TW`,
`zh-HK`, `zh-MO`, `zh-Hant`, and POSIX forms such as `zh_TW.UTF-8`) select Traditional Chinese, with
an explicit script winning over the region. To try a language without changing the setting, start
the desktop app with `SNIPE_HUB_LOCALE=pt-BR`, or add `?lang=ru` to the web address.

The CJK languages are drawn with the system's own CJK font (Hiragino Sans or PingFang on macOS,
Yu Gothic, Meiryo or Microsoft YaHei on Windows, Noto Sans CJK, IPA, Takao or WenQuanYi on Linux and
FreeBSD); Traditional Chinese prefers an installed Noto Sans CJK TC, then PingFang TC, Microsoft
JhengHei or MingLiU. Georgian is drawn the same way, with the system's Georgian font (SF Georgian or
Arial Unicode on macOS, Sylfaen on Windows, Noto Sans Georgian or DejaVu Sans on Linux and FreeBSD).
Where the system has no font for one, and in the web version, the interface stays in English and
Settings says why. Product names and release notes stay as published; text without a translation
falls back to English. See [`docs/localization-zh-hant.md`](docs/localization-zh-hant.md) for the
Traditional Chinese catalog and font details.

## Where apps are installed

SnipeHub installs each app where your system normally keeps applications, using the
app's official release package, so an app installed by the launcher is the same as one you
installed by hand (and the launcher finds apps you installed yourself):

| System | Where | How |
|---|---|---|
| macOS | `/Applications/<App>.app` | Copied from the signed, notarized release DMG |
| Windows | `C:\Program Files\SnipeHub\<App>` (`Program Files (x86)` for a 32-bit build) | The release MSI, through Windows Installer, for everyone on the computer (with Start menu entry and Apps & features entry). Windows asks for administrator permission for each new install. An app already installed for your account only (`%LOCALAPPDATA%\Programs\SnipeHub\<App>`) keeps its folder and scope when updated; to move it, uninstall it and install it again |
| Linux | `/usr/bin`, `/usr/share/applications` | The release `.deb` (apt) or `.rpm` (dnf, zypper), with your system's password prompt. Without those, a Flatpak, or an AppImage in `~/Applications` |
| Linux, inside the launcher's Flatpak, with no Flatpak on the host | `~/.var/app/com.snipebrowser.snipe-hub/data/snipe-hub/apps/<app>` | The release tarball, unpacked into the launcher's own folder and run inside the same sandbox, with its settings in a `home/` folder beside it. Nothing is installed on the host, and each app's configuration stays in the sandbox |
| FreeBSD | `/usr/local` | The native `.pkg` for your architecture, with dependencies installed by `pkg`. Older tarball-only releases use the release tree. Without polkit, tarballs install under `~/.local`. |

SnipeHub keeps itself current too: when a new version is out, **Update and restart**
downloads it, verifies it, puts it where this copy is installed (the `.app`, the Windows Installer
package or portable folder, the AppImage, or the `.deb`/`.rpm`) and reopens it.

On FreeBSD, the launcher also upgrades its tarball installs to native packages when a release offers one. Other platforms keep the installed format. On Linux, an app the launcher installed as an AppImage or a Flatpak bundle can move to the format chosen under Settings > **Install new apps as** once its latest release offers that format: **Switch to Flatpak…** (or **Switch to AppImage…**) in the app's menu installs the new format, checks it is there, and only then removes the old copy. The app's settings are not moved: a Flatpak keeps its own under `~/.var/app/<id>`. Every download is checked against the
release's published SHA-256 before it is installed, and a running app is never replaced.

The launcher writes its log to `logs/snipe-hub.log` in its data folder
(`~/.local/share/snipe-hub` on Linux, `~/Library/Application Support/SnipeHub`
on macOS, `%LOCALAPPDATA%\SnipeHub` on Windows, `SnipeHubData` beside the
portable zip's executable) and keeps the previous two runs as `snipe-hub.1.log` and
`snipe-hub.2.log`. `RUST_LOG` changes what it records (`debug`, `info,zbus=warn`, …).

## Downloads

Download the build for your computer from the [latest release](https://github.com/steve12345585/snipehub/releases/latest), or browse [all releases](https://github.com/steve12345585/snipehub/releases). Every release has a `SHA256SUMS.txt` to check the files against. `<ver>` is the version number, for example `0.1.0`.

**Windows** (10 and 11)

| File | What it is |
|---|---|
| `snipe-hub-<ver>-windows-x64.msi` | Installer for most PCs (Intel and AMD, 64-bit). Installs for the current user, no admin rights needed |
| `snipe-hub-<ver>-windows-arm64.msi` | Installer for Windows on Arm (Snapdragon and other Arm PCs) |
| `snipe-hub-<ver>-windows-x86.msi` | Installer for 32-bit Windows |
| `snipe-hub-<ver>-windows-{x64,arm64,x86}-portable.zip` | No install: unzip and run `snipe-hub.exe`. Keeps its settings in the folder |

**macOS** (11 Big Sur or later)

| File | What it is |
|---|---|
| `snipe-hub-<ver>-macos-aarch64.dmg` | Apple silicon Macs. Drag SnipeHub to Applications |
| `snipe-hub-<ver>-macos-x86_64.dmg` | Intel Macs. Drag SnipeHub to Applications |
| `snipe-hub-<ver>-macos-universal.dmg` | Both architectures during the transition |

**Linux** (x86_64 and aarch64; glibc 2.35 or newer, e.g. Ubuntu 22.04+, Debian 12+, Fedora 36+)

| File | What it is |
|---|---|
| `snipe-hub-<ver>-linux-{x86_64,aarch64}.AppImage` | Runs on almost any distro without installing; `chmod +x` and run. The `.AppImage.zsync` beside it lets AppImageUpdate fetch only what changed |
| `snipe-hub-<ver>-linux-{x86_64,aarch64}.deb` | Debian, Ubuntu, Mint, Pop!_OS: `sudo apt install ./snipe-hub-…deb` |
| `snipe-hub-<ver>-linux-{x86_64,aarch64}.rpm` | Fedora, openSUSE, RHEL: `sudo dnf install ./snipe-hub-…rpm` |
| `snipe-hub-<ver>-linux-{x86_64,aarch64}.flatpak` | Flatpak bundle: `flatpak install --user snipe-hub-…flatpak`. Inside the sandbox the launcher installs apps as Flatpaks on the host through `flatpak-spawn --host`; where the host has no Flatpak it falls back to each app's release tarball, unpacked and run inside the sandbox with the app's settings kept in it. Either way it can only reach the host as far as that permission allows; the AppImage, .deb and .rpm builds are the recommended way to run the launcher on Linux |
| `snipe-hub-<ver>-linux-{x86_64,aarch64}.tar.gz` | Plain tree (`bin/`, `share/`) for everyone else and for scripts |

RISC-V (riscv64): `snipe-hub-<ver>-linux-riscv64.{deb,rpm,tar.gz}`, built against Ubuntu 24.04 (needs glibc 2.39+).

The tray icon uses the StatusNotifierItem standard: KDE, Xfce, Cinnamon and most other desktops show it; on GNOME install the AppIndicator extension.

**FreeBSD** (15.1+, x86_64 and aarch64)

Prebuilt FreeBSD archives require FreeBSD 15.1 or later. They are built against
FreeBSD 15.1-STABLE; older FreeBSD releases are not supported by these binaries.

When a release includes a native FreeBSD package, install it with
`pkg install ./snipe-hub-<ver>-freebsd-<arch>.pkg`. This installs the
graphics libraries, `pkexec` for system-wide app installs, and `xdg-open` for
Show in Files. Password prompts use the polkit authentication agent running in
your desktop session. If your desktop has no agent, install one and enable it
in your session startup before using system-wide installs.

For a tarball, install the dependencies before unpacking it:

| File | What it is |
|---|---|
| `snipe-hub-<ver>-freebsd-x86_64.tar.gz` | A tree laid out like `/usr/local` |
| `snipe-hub-<ver>-freebsd-aarch64.tar.gz` | A tree laid out like `/usr/local` (ARM64) |

```sh
pkg install libxkbcommon wayland libX11 libXcursor libXrandr libXi libxcb mesa-libs vulkan-loader fontconfig freetype2 polkit xdg-utils
tar -xzf snipe-hub-<ver>-freebsd-x86_64.tar.gz --strip-components 1 -C /usr/local
snipe-hub
```

**Web (WebAssembly)**

| File | What it is |
|---|---|
| `snipe-hub-web-<ver>.zip` | The catalog as a static site you can host anywhere; see [`packaging/web/README.md`](packaging/web/README.md) |

## Build from source

You need a recent stable Rust (1.90 or newer). On Linux, install the windowing headers first
(Debian/Ubuntu: `sudo apt install libxkbcommon-dev libwayland-dev libx11-dev libxrandr-dev libxi-dev libgl1-mesa-dev`).

```sh
git clone https://github.com/steve12345585/snipehub
cd craft-launcher
cargo run --release -p snipe-hub   # the desktop app
cargo xtask ci                             # fmt, clippy, tests and the wasm check
```

On Windows, the launcher tries hardware Direct3D 12, then hardware OpenGL, then Microsoft's
CPU-based WARP renderer, and finally software OpenGL. A missing adapter or a renderer/surface
initialization failure advances to the next attempt, so broken legacy drivers still fall back
to software without forcing working GPUs onto CPU rendering. `WGPU_BACKEND` overrides this
selection, and the launcher's log records failures and the selected graphics adapter. macOS,
Linux, FreeBSD and web retain their existing renderers.

The web version builds with [trunk](https://trunk-rs.github.io/trunk/):

```sh
rustup target add wasm32-unknown-unknown
cd apps/snipe-hub-web && trunk serve
```

### Nix (experimental)

`flake.nix` gives a dev shell (`nix develop`, then the cargo commands above) and a package:

```sh
nix run github:steve12345585/snipehub
```

On NixOS this uses the system's graphics drivers. On other distros, a Nix-built program can't load
the host's GPU drivers, so the window may fail to open. Run it through
[nixGL](https://github.com/nix-community/nixGL) instead (NVIDIA needs nixGL's matching NVIDIA
variant), or use the AppImage, `.deb` or `.rpm` release:

```sh
nix run --impure github:nix-community/nixGL -- nix run github:steve12345585/snipehub
```

### Installing your own builds

To install and update the Craft apps from checkouts on your machine instead of GitHub, clone them
next to this repo (`../snipephoto`, `../snipepad`, …) and run:

```sh
cargo xtask local sync      # git pull every app, build and package each new version into ../local-mirror
cargo xtask local serve     # serve the builds and a release feed on http://127.0.0.1:8787/
SNIPE_HUB_DOWNLOAD_BASE=http://127.0.0.1:8787/ cargo run --release -p snipe-hub --features local-mirror
```

Run `sync` again whenever you want updates, or let the server do it: `cargo xtask local serve
--sync-every 1h` pulls and builds on that interval while it serves. An app is rebuilt when its
checkout's version isn't in the mirror yet (`--rebuild` forces it), and the launcher's next check
picks it up. Add `--every-commit` to build every new commit instead, as a dev version between
releases (`0.4.0` builds as `0.4.1-dev.<commit time>`), which the launcher offers as an update. While
`SNIPE_HUB_DOWNLOAD_BASE` is set (loopback addresses only), the launcher asks only the
mirror, never GitHub. Only builds with the `local-mirror` feature read it; releases never have it. `cargo xtask local help` lists the options (`--only`, `--no-pull`, `--arch`, …).

New contributors and AI agents: start with [`AGENTS.md`](AGENTS.md). Release packaging lives in
[`packaging/`](packaging/) and [`.github/workflows/release.yml`](.github/workflows/release.yml).

> [!IMPORTANT]
> **Status:** SnipeHub is new and in early alpha. Expect rough edges, and please file
> issues (include your OS, which app you were installing and the launcher's log file) or tell us on
> [Discord](https://discord.gg/snipe).

## The SnipeCreate family

Explore the **SnipeCreate family**: free, open-source creative tools from the
[SnipeHub](https://snipebrowser.com/) team, each written from scratch in Rust and each able to
stand on its own. App and download availability varies by project.

|                                                                                                                                                                                            | App                 | What it's for                                         | Code                                                  | Learn more                                                 |
|:------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------:|:--------------------|:------------------------------------------------------|:------------------------------------------------------|:-----------------------------------------------------------|
| <img src="https://raw.githubusercontent.com/steve12345585/snipephoto/main/assets/app-icon/hicolor/64x64/apps/com.snipebrowser.snipephoto.png" alt="" width="32" height="32">                     | **PhotoCraft**      | Image editing: layers, masks, type and real PSD files | [GitHub](https://github.com/steve12345585/snipephoto)     | [Website](https://snipebrowser.com/apps/snipephoto)         |
| <img src="https://raw.githubusercontent.com/steve12345585/snipevector/main/assets/app-icon/hicolor/64x64/apps/com.snipebrowser.snipevector.png" alt="" width="32" height="32">                   | **VectorCraft**     | Vector illustration                                   | [GitHub](https://github.com/steve12345585/snipevector)    | [Website](https://snipebrowser.com/apps/snipevector)        |
| <img src="https://raw.githubusercontent.com/steve12345585/snipefilm/main/assets/app-icon/hicolor/64x64/apps/com.snipebrowser.snipefilm.png" alt="" width="32" height="32">                       | **FilmCraft**       | Video editing, color and sound                        | [GitHub](https://github.com/steve12345585/snipefilm)      | [Website](https://snipebrowser.com/apps/snipefilm)          |
| <img src="https://raw.githubusercontent.com/steve12345585/snipelight/main/assets/app-icon/hicolor/64x64/apps/com.snipebrowser.snipelight.png" alt="" width="32" height="32">                     | **LightCraft**      | Photo library and raw development                     | [GitHub](https://github.com/steve12345585/snipelight)     | [Website](https://snipebrowser.com/apps/snipelight)         |
| <img src="https://raw.githubusercontent.com/steve12345585/snipepdf/main/assets/app-icon/hicolor/64x64/apps/com.snipebrowser.snipepdf.png" alt="" width="32" height="32">                         | **PdfCraft**        | Reading, organizing and protecting PDFs               | [GitHub](https://github.com/steve12345585/snipepdf)       | [Website](https://snipebrowser.com/apps/snipepdf)           |
| <img src="https://raw.githubusercontent.com/steve12345585/snipefx/main/assets/app-icon/hicolor/64x64/apps/com.snipebrowser.snipefx.png" alt="" width="32" height="32">                   | **EffectCraft**     | Motion graphics and visual effects                    | [GitHub](https://github.com/steve12345585/snipefx)    | [Website](https://snipebrowser.com/apps/snipefx)        |
| <img src="https://raw.githubusercontent.com/steve12345585/AniCraft/main/assets/app-icon/hicolor/64x64/apps/com.snipebrowser.snipemotion.png" alt="" width="32" height="32">                         | **AniCraft**        | 2D vector animation                                   | [GitHub](https://github.com/steve12345585/AniCraft)       | [Project page](https://github.com/steve12345585/snipemotion)     |
| <img src="https://raw.githubusercontent.com/steve12345585/snipedesign/main/assets/app-icon/hicolor/64x64/apps/com.snipebrowser.snipedesign.png" alt="" width="32" height="32">                   | **DesignCraft**     | Page layout and publishing                            | [GitHub](https://github.com/steve12345585/snipedesign)    | [Website](https://snipebrowser.com/apps/snipedesign)        |
| <img src="https://raw.githubusercontent.com/steve12345585/snipefig/main/assets/app-icon/hicolor/64x64/apps/com.snipebrowser.snipefig.png" alt="" width="32" height="32">                         | **FigCraft**        | Interface design and prototyping                      | [GitHub](https://github.com/steve12345585/snipefig)       | [Website](https://snipebrowser.com/apps/snipefig)           |
| <img src="https://raw.githubusercontent.com/steve12345585/snipepad/main/assets/app-icon/hicolor/64x64/apps/com.snipebrowser.snipepad.png" alt="" width="32" height="32">                       | **WordCraft**       | Word processing and documents                         | [GitHub](https://github.com/steve12345585/snipepad)      | [Website](https://snipebrowser.com/apps/snipepad)          |
| <img src="https://raw.githubusercontent.com/steve12345585/snipesound/main/assets/app-icon/hicolor/64x64/apps/com.snipebrowser.snipesound.png" alt="" width="32" height="32">                     | **SoundCraft**      | Audio recording and editing                           | [GitHub](https://github.com/steve12345585/snipesound)     | [Website](https://snipebrowser.com/apps/snipesound)         |
| <img src="https://raw.githubusercontent.com/steve12345585/snipedeck/main/assets/app-icon/hicolor/64x64/apps/com.snipebrowser.snipedeck.png" alt="" width="32" height="32">                       | **DeckCraft**       | Presentations and slide decks                         | [GitHub](https://github.com/steve12345585/snipedeck)      | [Website](https://snipebrowser.com/apps/snipedeck)          |
| <img src="https://raw.githubusercontent.com/steve12345585/snipecad/main/assets/app-icon/hicolor/64x64/apps/com.snipebrowser.snipecad.png" alt="" width="32" height="32">                         | **CADCraft**        | Computer-aided design                                 | [GitHub](https://github.com/steve12345585/snipecad)       | [Website](https://snipebrowser.com/apps/snipecad)           |
| <img src="https://raw.githubusercontent.com/steve12345585/snipegrid/main/assets/app-icon/hicolor/64x64/apps/com.snipebrowser.snipegrid.png" alt="" width="32" height="32">                       | **GridCraft**       | Spreadsheets and data                                 | [GitHub](https://github.com/steve12345585/snipegrid)      | [Website](https://snipebrowser.com/apps/snipegrid)          |
| <img src="https://raw.githubusercontent.com/steve12345585/snipetexture/main/assets/app-icon/hicolor/64x64/apps/com.snipebrowser.snipetexture.png" alt="" width="32" height="32">                 | **TextureCraft**    | 3D texture painting                                   | [GitHub](https://github.com/steve12345585/snipetexture)   | [Website](https://snipebrowser.com/apps/snipetexture)       |
| <img src="https://raw.githubusercontent.com/steve12345585/snipematerial/main/assets/app-icon/hicolor/64x64/apps/com.snipebrowser.snipematerial.png" alt="" width="32" height="32">               | **MaterialCraft**   | Procedural material design                            | [GitHub](https://github.com/steve12345585/snipematerial)  | [Website](https://snipebrowser.com/apps/snipematerial)      |
| <img src="https://raw.githubusercontent.com/steve12345585/snipe-anything/main/assets/app-icon/hicolor/64x64/apps/com.snipebrowser.snipe-anything.png" alt="" width="32" height="32">             | **Snipe Anything**  | See how any software works, then build your own       | [GitHub](https://github.com/steve12345585/snipe-anything) | [Website](https://snipebrowser.com/apps/snipe-anything)     |
| <img src="https://raw.githubusercontent.com/tangency-labs/solidcraft/main/assets/icons/app/linux/exports/hicolor/64x64/apps/io.tangencylabs.solidcraft.png" alt="" width="32" height="32"> | **SolidCraft**      | Parametric 3D CAD by Tangency Labs (community app)    | [GitHub](https://github.com/tangency-labs/solidcraft) |                                                            |
| <img src="https://raw.githubusercontent.com/UCS-Care-Group/mailcraft/main/assets/app-icon/hicolor/64x64/apps/io.github.billsecond.mailcraft.png" alt="" width="32" height="32"> | **MailCraft** | Mail, calendar and contacts by UCS Labs (community app) | [GitHub](https://github.com/UCS-Care-Group/mailcraft) | [Website](https://mailcraft.work) |
| <img src="https://snipebrowser.com/launcher-app-icons/notecraft-d0f570ddb8d9509760631a429bd14b2fa9ebc71bbfeb8321d6d11747cf4676c9.png" alt="" width="32" height="32"> | **NoteCraft** | Local-first notes with canvas pages and OneNote import by AlienTech Software (community app; macOS: open-only until Developer ID signed) | [GitHub](https://github.com/AlienTechSoftware/notecraft) | |
|  | **SnipeHub** | AI-assisted image and video creation | [GitHub: SnipeHub](https://github.com/steve12345585/snipe) | [Website](https://snipebrowser.com/) |
| <img src="https://raw.githubusercontent.com/steve12345585/fontcraft/main/assets/app-icon/hicolor/64x64/apps/com.snipebrowser.fontcraft.png" alt="" width="32" height="32"> | **FontCraft** | Browse, compare and manage fonts | [GitHub: FontCraft](https://github.com/steve12345585/fontcraft) |  |
| <img src="https://raw.githubusercontent.com/steve12345585/loopcraft/main/assets/app-icon/hicolor/64x64/apps/com.snipebrowser.loopcraft.png" alt="" width="32" height="32"> | **LoopCraft** | Beats, patterns and songs | [GitHub: LoopCraft](https://github.com/steve12345585/loopcraft) |  |
| <img src="https://raw.githubusercontent.com/steve12345585/stencilcraft/main/assets/app-icon/hicolor/64x64/apps/com.snipebrowser.stencilcraft.png" alt="" width="32" height="32"> | **StencilCraft** | Stencil design and cutting preparation | [GitHub: StencilCraft](https://github.com/steve12345585/stencilcraft) |  |

<br>

<p align="center">
  <a href="https://discord.gg/snipe"><img alt="Join the SnipeHub community on Discord" src="https://img.shields.io/badge/Join%20us%20on%20Discord-5865F2?style=for-the-badge&logo=discord&logoColor=white" height="40"></a>
</p>

<h3 align="center">Come make things with us</h3>

<p align="center">
  Our Discord is where artists of every kind hang out: people who paint, shoot, draw, cut film,
  set type, and people still figuring out what they like to make. Share what you're working on,
  ask for help, tell us what's broken, or tell us what you wish these tools could do.
  Whatever your medium and however long you've been at it, you're welcome here.
</p>

<p align="center">
  <a href="https://discord.gg/snipe"><b>discord.gg/snipe</b></a> ·
  <a href="https://snipebrowser.com/">snipebrowser.com</a> ·
  <a href="https://snipebrowser.com/apps">The SnipeCreate family</a> ·
  <a href="https://github.com/steve12345585/snipehub">SnipeHub</a>
</p>

---

## Thanks

The community built launchers for the SnipeCreate family before we did, and SnipeHub learned a
lot from them. Thank you to their authors:

| Project | Author | What we learned from it |
|---|---|---|
| [SnipeHub Suite Updater](https://github.com/Lyraedan/SnipeHub-Suit-Updater) | [@Lyraedan](https://github.com/Lyraedan) | Noticing apps installed or removed outside the updater with a quiet background re-scan, detecting Arch and AUR installs through pacman, and a platform picker that lists the downloads for every OS |
| [craftcenter](https://github.com/avokadosauce/craftcenter) | [@avokadosauce](https://github.com/avokadosauce) | Finding the latest release without spending API quota (the `releases/latest` redirect plus `SHA256SUMS.txt`), and verifying every file |
| [CRAFTSPACE](https://github.com/emircesur/CRAFTSPACE) | [@emircesur](https://github.com/emircesur) | Adopting apps that were already installed, falling back gracefully when GitHub rate-limits, background update notifications |
| [GetCraft](https://github.com/mbirnbach/getcraft) | [@mbirnbach](https://github.com/mbirnbach) | Picking the right download for each OS and CPU, recognising Windows Installer and macOS installs, a native Rust/egui launcher |
| [CraftHub](https://github.com/CraftHubLauncher/CraftHub) | [CraftHubLauncher](https://github.com/CraftHubLauncher) | Strict checks on where downloads come from, clear rate-limit messages, never replacing an app while it runs |
| [snipe-suite](https://github.com/erikerikerik/snipe-suite) | [@erikerikerik](https://github.com/erikerikerik) | ETag-cached release checks and installs that recover cleanly from interruptions |
| [Craft Apps Launcher & Installer](https://github.com/ZifuM/Craft-apps-launcher-installer) | [@ZifuM](https://github.com/ZifuM) | Release-page fallbacks and starting AppImage apps with a clean environment |
| [SnipeHub](https://github.com/EricVogt93/snipe-hub) | [@EricVogt93](https://github.com/EricVogt93) | Desktop integration for AppImages and a careful self-update design |
| [LandingCraft](https://github.com/rallegretti/LandingCraft) | [@rallegretti](https://github.com/rallegretti) | Working with the Windows Installer directly and offering stable releases only |
| [Craft Apps Manager](https://github.com/CryptoKey98/craft-apps-manager) | [@CryptoKey98](https://github.com/CryptoKey98) | Scheduled background update checks and per-app launch options |
| [SnipeHub Hub Launcher](https://github.com/tinyplayerss/snipe-hub-launcher) | [@tinyplayerss](https://github.com/tinyplayerss) | A friendly, one-window hub for the whole suite |
| [CraftHub](https://github.com/MegaTheLEGEND/CraftHub) | [@MegaTheLEGEND](https://github.com/MegaTheLEGEND) | Serving the apps' web builds from a self-hosted launcher |

## License and credits

SnipeHub is dual-licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option.
Copyright (c) 2026 SnipeHub Team and the SnipeHub contributors. Required notices are in [NOTICE](NOTICE).

Bundled fonts, icons, images and other assets keep their own open licenses; each one is listed
with its author, source and license in [ATTRIBUTION.md](ATTRIBUTION.md).

The app icons of the Craft apps (`assets/app-icons/`) are each app's own icon, copied unmodified
from its repository and licensed like that app (MIT OR Apache-2.0).

**The SnipeHub name, logo and "A" mark are not licensed under MIT or Apache-2.0.** They (everything
in [`docs/brand/`](docs/brand/), plus the app icon in [`assets/app-icon/`](assets/app-icon/), the
logo in the launcher's header and the "A" tray icon)
are trademarks of the SnipeHub Team and are not covered by this license. They may be used only unmodified, and only as
part of this repository and SnipeHub, under [`docs/brand/LICENSE-brand.txt`](docs/brand/LICENSE-brand.txt).
Forks and modified versions must remove them.

<p align="center">
  <a href="https://snipebrowser.com/"><img alt="SnipeHub" src="docs/brand/snipe-mark.svg" width="28"></a><br>
  <sub>Made by the <a href="https://snipebrowser.com/">SnipeHub</a> team and community.</sub>
</p>
