# Releasing

The version lives only in `[workspace.package] version` in the root `Cargo.toml`
(`cargo xtask version`, `cargo xtask version set X.Y.Z[-pre]`). Pushing to the `release` branch runs
`.github/workflows/release.yml`, which builds every platform and creates the draft GitHub Release
**SnipeHub v<version>** with `SHA256SUMS.txt`.

Release asset names are fixed; the launcher's own self-update and the README rely on them:

| Platform | Files |
|---|---|
| Windows | `snipe-hub-<ver>-windows-{x64,x86,arm64}.msi`, `…-windows-{x64,x86,arm64}-portable.zip` |
| macOS | `snipe-hub-<ver>-macos-universal.dmg` |
| Linux | `snipe-hub-<ver>-linux-{x86_64,aarch64}.{AppImage,AppImage.zsync,deb,rpm,tar.gz,flatpak}`, `snipe-hub-<ver>-linux-riscv64.{deb,rpm,tar.gz}` |
| FreeBSD | `snipe-hub-<ver>-freebsd-x86_64.tar.gz` |
| Web | `snipe-hub-web-<ver>.zip` |

Packaging facts the code relies on:

- The Windows MSI is **per-user** (no UAC prompt), by default into
  `%LOCALAPPDATA%\Programs\SnipeHub`. Double-clicked it opens a WixUI setup wizard
  (Welcome; a folder page with a "Create a desktop shortcut" box; Ready; progress; Finish with
  "Launch"), whose art `package.ps1` draws at build time; self-update runs it with `/passive`, no
  wizard. The folder and the shortcut choice are recorded under
  `HKCU\Software\Snipe Group Limited\SnipeHub` (`InstallDir`,
  `DesktopShortcutChoice`) and reused by the next version, and `self_update.rs` reads `InstallDir`
  to know the running copy came from the MSI. Its shortcuts set AppUserModelID
  `com.snipebrowser.snipe-hub`, which toast notifications need. `portable.txt` beside the exe switches on portable mode
  (`SnipeHubData\` next to the exe).
- The macOS bundle is `SnipeHub.app` (executable `Contents/MacOS/SnipeHub`), a
  normal Dock app that can also sit in the menu bar; `LSUIElement` is not set.
- Linux: the tray uses StatusNotifierItem over D-Bus and notifications use
  `org.freedesktop.Notifications`, both in pure Rust (no GTK, appindicator or libdbus).
- Inside the Flatpak launcher (`process::in_sandbox()`), apps normally install as host Flatpaks
  and run through `flatpak-spawn --host`. When the host has no usable Flatpak — none installed,
  or `flatpak-spawn` not allowed — `linux::order_available_kinds` offers the release tarball
  instead: it is unpacked into `<data>/apps/<app>` (`bin/`, `share/`) and run with `HOME` =
  `<data>/apps/<app>/home`, so a Craft App's settings stay in the sandbox. An update swaps
  `bin/` and `share/` and keeps `home/`; removing the app takes those two folders only. Outside
  a sandbox the tarball is not on offer at all.
- `--socket=pulseaudio` in the launcher manifests is for an app running *inside* the sandbox
  (SoundCraft's ALSA reaches the runtime's PulseAudio plugin through it); it also covers the
  microphone, which SoundCraft records through.
- `build.rs` reads `SNIPE_HUB_BUILD_SHA` / `SNIPE_HUB_BUILD_DATE` and, on Windows,
  embeds `assets/app-icon/snipe-hub.ico`, failing the build when
  `SNIPE_HUB_REQUIRE_WINRES=1` and it can't.

## Signed catalog at build and runtime

For an offline or reproducible build, set `SNIPE_HUB_CATALOG_DIR` to a pinned downstream
`snipehub-assets` checkout. The build accepts either `published/launcher-catalog.toml` with its
detached `.sig` or a root-level signed `launcher-catalog.toml` pair, and reads content-addressed
icons from `app-icons/` (with the older `launcher-app-icons/` layout still accepted for pinned
snapshots). The build verifies the signature and icon digests. The default network build uses a
verified cache under the Cargo target directory (or `SNIPE_HUB_CATALOG_CACHE_DIR`). Windows
packaging consumes the verified icons emitted by that exact build, without a second network fetch.
With `-SkipBuild`, pass `-CatalogOutputDir` if multiple core build outputs exist.

The first downstream trust-root milestone signs catalog metadata, icons, screenshots and notices,
but does not yet reproduce upstream's static release-metadata enrichment. Apps and channels without
signed release tables continue to use the approved GitHub release source. Automated Nightly
installation/update checks intentionally still use the GitHub Nightly verifier, which validates the
platform-specific descriptor and checksums and retains the existing scheduling and rollback
protections. A signed discovery entry alone is not permission to install a Nightly.
