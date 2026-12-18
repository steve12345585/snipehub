# Downstream migration passes

This note records the ordering problem in the SnipeHub downstream migration so later passes do not
try to solve circular dependencies in the wrong order.

## The loop

The migration has a genuine bootstrap loop:

1. SnipeHub's core needs a hardcoded, build-time catalog and icon baseline so first launch, offline
   use and catalog verification never depend on unsigned runtime data.
2. The final versions of those assets cannot exist until the downstream applications exist and can
   generate their own approved icons, screenshots and details-page material.
3. Those downstream applications need the launcher/core trust root to exist first so there is a
   defined catalog format, signing key, asset repository and installation policy to target.
4. Once the application assets exist, they must be fed back into `snipehub-assets`, signed there,
   and then re-consumed by SnipeHub core.

So the ordering is not optional: **the core hardcode/trust bootstrap comes first; generated
application assets close the loop at the end.**

## What “assets go back into core” means

Do not manually copy unsigned generated catalog output into SnipeHub. The correct end-state flow is:

```text
downstream application repositories
  -> generate approved icons/screenshots/details material
  -> copy or reference those artifacts in snipehub-assets with attribution
  -> validate and sign the catalog/notices in snipehub-assets
  -> publish a new immutable screenshot tag when screenshots change
  -> update SnipeHub core pins such as SCREENSHOTS_REV and rebuild
  -> SnipeHub's build script verifies and embeds the signed catalog/icons
```

The core therefore receives the assets as **verified build input**, not as trusted unsigned source
files committed ad hoc.

## Completed foundation

Already completed in the first trust-root pass:

- `steve12345585/snipe-libs` exists and SnipeHub uses it for the shared `craft-*` library crates.
- `steve12345585/snipehub-assets` exists as the downstream catalog/assets repository.
- A Snipe-controlled Ed25519 catalog signing key was generated.
- The private key exists only as the `LAUNCHER_CATALOG_SIGNING_KEY` GitHub Actions secret.
- The matching public key is committed in `snipehub-assets` and pinned in SnipeHub.
- `published/launcher-catalog.toml`, its signature, `published/launcher-announcements.toml` and its
  signature are produced and verified by the assets workflow.
- SnipeHub fetches catalog, icons, screenshots and notices from the downstream assets repository.
- The live downstream signed catalog path was verified end to end.

This is a trust-root migration, not completion of the downstream application catalog.

## Deliberate temporary boundary

The signed catalog currently contains metadata, icons, screenshot references and notices. It does
not yet reproduce upstream's enriched stable/prerelease/Nightly release tables. Release discovery
continues through SnipeHub's existing approved GitHub fallback. Do not treat the trust-root catalog
as proof that release enrichment is done.

The current catalog also still contains upstream and third-party application entries. Those entries
are compatibility metadata so existing installations can be catalogued and managed. They are not
proof that the downstream application set, downstream branding or downstream asset generation is
finished.

## Later passes

### 1. Core hardcoded baseline and policy cleanup

Purpose: make the core bootstrap explicit and safe before trying to replace application assets.

Cover:

- which app entries remain in the build-time core catalog during migration;
- which entries are upstream compatibility entries versus downstream-owned entries;
- which icons are bundled for offline use and why;
- exact catalog policy for adding, renaming or removing official and community applications;
- exact behavior when the signed catalog is missing, stale, invalid or metadata-only;
- screenshot revision pinning through `SCREENSHOTS_REV`;
- removal of stale upstream operational assumptions that are no longer part of the trust root.

Exit condition: the core has a coherent hardcoded bootstrap even while final downstream application
assets do not yet exist.

### 2. Compliance, legal text and protected-brand cleanup

Purpose: make the public downstream product legally and culturally clean before it is treated as a
real release.

Cover:

- residual protected ArtCraft/Storyteller branding in user-visible text;
- inherited agent/tool configuration such as `.coderabbit.yaml` and `CLAUDE.md` where they are not
  wanted downstream;
- `AGENTS.md` downstream ownership and rules;
- README, notices, license summaries, about text, package metadata and installer text;
- attribution that remains factually required versus branding that must not be presented as Snipe
  product identity;
- commit-message and author hygiene for all new downstream work.

Exit condition: nothing implies SnipeHub is an upstream product, while required upstream provenance
remains intact.

### 3. Application inventory and fork matrix

Purpose: decide exactly which applications are in scope before generating assets.

For every catalog entry, record:

- upstream repository;
- downstream fork/repository, if any;
- downstream application name;
- whether it is official, community, compatibility-only, or removed;
- whether a 32-bit Linux lane exists;
- whether releases are upstream, downstream, or absent;
- icon status;
- screenshot status;
- details-page copy status;
- package identity and signing/notarisation status;
- whether the entry may remain in the final SnipeHub catalog.

Exit condition: no application asset work starts without knowing which entries are real downstream
products and which are temporary compatibility metadata.

### 4. Downstream application asset generation

Purpose: generate the missing application-owned material.

Cover for each downstream application:

- final application icon in required sizes/formats;
- Pre-Release/Nightly icon variant;
- details-page screenshots at the catalog-required dimensions;
- details-page copy, feature text and captions;
- asset provenance and licence records;
- reproducible generation/export path where practical;
- whether the asset is original downstream work, upstream-derived permitted work, or incompatible
  and therefore excluded.

Exit condition: every downstream application that will remain in the catalog has approved assets
available for ingestion into `snipehub-assets`.

### 5. Ingest assets into `snipehub-assets`

Purpose: turn application-owned outputs into signed catalog inputs.

Cover:

- content-addressed `app-icons/<app-id>-<sha256>.png` files;
- content-addressed `nightly-icons/<app-id>-<sha256>.png` files;
- updated attribution and licence files;
- screenshot directories and a new immutable screenshot tag (`v2`, `v3`, ...);
- catalog metadata and details-page entries;
- removal or retirement of compatibility-only entries when appropriate;
- `python3 tools/validate_catalog.py`;
- workflow signing and verification of the published outputs.

Exit condition: the public signed catalog represents the intended downstream application set, not
merely the inherited upstream set.

### 6. Close the loop in SnipeHub core

Purpose: feed the generated downstream asset state back into the launcher.

Cover:

- update `SCREENSHOTS_REV` to the new immutable tag;
- verify icon URL policy still matches the final asset layout;
- rebuild so the core embeds the new verified catalog/icons;
- confirm no temporary compatibility-only hardcode remains unintentionally;
- run offline/cache/tamper tests;
- run the live signed-catalog test;
- verify screenshots, notices and icons over unauthenticated public URLs.

Exit condition: the hardcoded/bootstrap core state and the signed downstream asset state are the
same logical catalog generation.

### 7. Release metadata enrichment

Purpose: replace the temporary GitHub-release fallback boundary.

Cover:

- downstream reconciliation of stable, prerelease and Nightly release metadata;
- correct `generated_at`/per-app `fetched_at` semantics;
- freshness and rollback rules;
- exact checksums and asset URLs;
- explicit Nightly absence semantics;
- launcher release metadata where appropriate;
- rate-limit and failure behavior;
- tests that currently had to be relaxed for the metadata-only first milestone.

Exit condition: the signed catalog can once again provide fresh release answers without unnecessary
GitHub polling, while GitHub remains only the intended fallback.

### 8. Hosting and operations hardening

Purpose: move beyond temporary migration infrastructure.

Cover:

- whether raw GitHub remains acceptable or a Snipe-controlled static host replaces it;
- repository branch protection and required workflow checks;
- release immutability;
- key rotation procedure;
- incident procedure if the signing key is exposed;
- monitoring for failed catalog workflow runs;
- cache behavior if GitHub/raw hosting is unavailable;
- public visibility requirements for every runtime URL.

Exit condition: catalog publication is repeatable, reviewable and operable without relying on chat
or local machine state.

### 9. SnipeOffice and downstream application proof integration

Purpose: finish the application-specific lanes after the core/bootstrap ordering is stable.

Cover:

- SnipeOffice catalog entries;
- 32-bit lane requirements;
- package/release naming;
- icon and screenshot generation;
- install/update/remove proof;
- upstream-catalog compatibility proof where required.

Exit condition: SnipeOffice is integrated as a real downstream product rather than a proof embedded
beside the inherited catalog.

## Final clean-pass checklist

Before calling the downstream migration complete, verify all of the following in one pass:

- no private keys or tokens in any public repository or history;
- no agent attribution in new downstream commit messages;
- no misleading upstream product identity in user-visible text;
- upstream attribution and licence provenance remain accurate;
- `snipehub-assets` validation passes;
- workflow signing and signature verification pass;
- local and remote signed catalog bytes match;
- local and remote notices bytes match;
- catalog icons match their content-addressed SHA-256 names;
- screenshot tag is immutable and matches `SCREENSHOTS_REV`;
- SnipeHub builds without relying on a local catalog override;
- the live signed-catalog test passes;
- offline/tampered-cache behavior passes;
- release metadata behavior matches the documented boundary for that pass;
- all remaining upstream entries are intentional compatibility entries, explicitly documented as
  such, or removed.
