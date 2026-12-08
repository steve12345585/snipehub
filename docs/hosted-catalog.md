# Signed hosted catalog

SnipeHub's hosted catalog is downstream-controlled. The editable source catalog, icons,
screenshots, validation and signing workflow live in `steve12345585/snipehub-assets`.
That repository is downstream of `storytold/craft-launcher-assets`; upstream provenance remains in
its history and attribution files.

During the GitHub-hosted migration step, desktop and web builds fetch:

- `https://raw.githubusercontent.com/steve12345585/snipehub-assets/main/published/launcher-catalog.toml`
- `https://raw.githubusercontent.com/steve12345585/snipehub-assets/main/published/launcher-catalog.toml.sig`

These URLs are temporary product infrastructure. The cryptographic signature is the trust root,
not GitHub or the host name. A Snipe-controlled static host should replace them before a final
release. While `snipehub-assets` remains private, the raw URLs are not anonymously reachable;
development builds must use `SNIPE_HUB_CATALOG_DIR` or wait until the repository or an equivalent
published artifact is publicly readable.

## Key and signature

The signature is base64 encoding of a 64-byte Ed25519 detached signature over the exact TOML
bytes, with optional surrounding whitespace. Verification uses the SPKI PEM public key in
`crates/core/assets/launcher-catalog-public-key.pem` before parsing.

The corresponding private key belongs only in the `snipehub-assets` GitHub Actions secret
`LAUNCHER_CATALOG_SIGNING_KEY`. It is never read or bundled by the launcher and must never be
committed. The same public key is committed in `snipehub-assets` so the signing workflow verifies
that the configured secret belongs to the key pinned here.

This is a single pinned key. Rotation requires a launcher update; there is no manifest-authorized
next key, signed expiry or rollback counter in this schema. The signature authenticates content,
not freshness.

## Build-time snapshot

The core build script fetches and verifies the signed catalog at build time, embeds the verified
bytes and icons, and generates the offline app/details data. A previously verified build cache is
used when the host is temporarily unavailable. `SNIPE_HUB_CATALOG_DIR` may point at a local
`snipehub-assets` checkout for downstream development; it accepts either the published pair or a
signed root `catalog.toml` pair and uses the checkout's content-addressed icons.

At runtime, desktop stores the TOML and signature together in an atomic `launcher-catalog.json`
beside the release-feed cache. Web uses browser local storage. Every cache read verifies the
signature again. Network failures, missing signatures, invalid signatures, invalid documents or
unavailable storage preserve the verified cache, then the bundled list.

The active catalog is immutable for the process lifetime. Only one bounded snapshot is interned
per process. Missing bundled apps are appended to the hosted list so an installed copy remains
manageable after a hosted entry disappears.

## Current release-metadata boundary

The first downstream trust-root milestone signs catalog metadata, icons, screenshots and notices.
It does not yet reproduce upstream's static release-metadata enrichment. Apps or channels without
release tables in the signed catalog continue to use SnipeHub's existing approved GitHub release
fallback, including checksum verification. Adding downstream release reconciliation is later work,
not a silent part of this milestone.

## Catalog policy

The signed file updates app copy, colours, details, desktop categories, window class, icons and
display order. Invalid rows are skipped, unknown fields ignored, and a document with no valid rows
is rejected. New official upstream apps can be added within the existing migration source policy:
a lowercase safe ID, matching `storytold/<id>` repository, ArtCraft publisher/team, default bundle
ID and no legacy aliases. Existing app names, aliases, bundle IDs, repositories, publishers and
macOS signing teams stay pinned to the bundled entry. A signature cannot add an unapproved
community app or change an existing install identity.

Icons must use the downstream repository's app-ID/hash filenames and pass SHA-256 and PNG
size/dimension checks before decoding. Screenshots remain JPEGs at the launcher's pinned downstream
assets tag, with byte and pixel checks. Package checksums and operating-system publisher checks
continue to apply to installations.

Limits: 1 MiB catalog, 128-byte encoded signature, 64 hosted apps, 16 features and screenshots per
app, 256 KiB/512×512 PNG icons. Redirects are refused for catalog resources.

To validate the published catalog through the desktop HTTP/cache/activation path without installing
any app:

```sh
cargo test -p snipe-hub-native live_catalog_is_verified_cached_and_activated -- --ignored
```

This opt-in network test uses temporary storage and checks the pinned signature, accepted entries,
activation and icon hashes. Normal CI stays offline.

Announcements and alerts use the same key and checks from their own signed file: see
[announcements.md](announcements.md).
