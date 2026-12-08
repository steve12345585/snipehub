# SnipeHub app icon

The SnipeHub icon and wordmark are derived from the supplied SnipeHub artwork in the owner's
brand export: `Craft/SNIPEHUB-icon.png` and `Craft/SNIPEhUB-WORD.png` (with matching PSD source
files beside them). These are Snipe Group Limited brand assets, not upstream ArtCraft marks.

The scalable SVG files currently embed the PNG artwork as a raster image. That is deliberate for
this proof: it preserves the supplied downstream artwork exactly instead of tracing or redrawing it.
A dedicated vector SnipeHub mark can replace them later without changing the package identity.

## Files

- `snipe-hub.svg`: scalable icon wrapper embedding the supplied raster icon; also copied into the hicolor scalable icon slot.
- `snipe-hub-1024.png`: 1024 px render used by macOS packaging.
- `snipe-hub-wordmark.svg`: scalable wordmark wrapper embedding the supplied raster wordmark.
- `snipe-hub-wordmark-light.png`, `snipe-hub-wordmark-dark.png`: header wordmark artwork.
- `snipe-hub.icns`: macOS bundle icon (`CFBundleIconFile`).
- `snipe-hub.ico`: Windows icon, embedded in the `.exe` by `apps/snipe-hub/build.rs` and used
  by the MSI.
- `hicolor/<size>/apps/com.snipebrowser.snipe-hub.png` (16–512) and
  `hicolor/scalable/apps/com.snipebrowser.snipe-hub.svg`: Linux icon theme.
- `snipe-hub-tray-44.png` and `snipe-hub-tray-64.png`: tray/menu-bar icons.

## Regenerate

The committed files are generated outputs. The proof assets were produced from the downstream PNG
with platform image tooling; `cargo xtask ico` and `cargo xtask icns` pack the Windows and macOS
container formats. Replace the source artwork before regenerating if a dedicated SnipeHub vector
is supplied.
