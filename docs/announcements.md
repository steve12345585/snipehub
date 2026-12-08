# Announcements and alerts

SnipeHub shows notices only from a downstream signed file, using the same Ed25519 key as the
hosted catalog ([adr/0002](adr/0002-notices-come-only-from-a-signed-website-file.md)):

- `https://raw.githubusercontent.com/steve12345585/snipehub-assets/main/published/launcher-announcements.toml`
- `https://raw.githubusercontent.com/steve12345585/snipehub-assets/main/published/launcher-announcements.toml.sig`

The signature is a base64 Ed25519 detached signature over the exact TOML bytes. The private key is
the `LAUNCHER_CATALOG_SIGNING_KEY` GitHub Actions secret in `steve12345585/snipehub-assets`
(see [hosted-catalog.md](hosted-catalog.md)). These GitHub-hosted URLs are temporary migration
infrastructure and should move to a Snipe-controlled static host before final release.

Announcements are listed in the bell in the header; alerts open as a dialog the user must
acknowledge. A launcher that has never fetched a valid file shows nothing. One that has keeps its
verified copy: a missing file or a bad signature leaves the last good notices in place, so deleting
the file does not withdraw them. To withdraw notices, publish a signed file without them (a file
with no rows is valid); launchers drop them at their next successful fetch.

```toml
[[announcements]]
id = "snipeoffice-launch"          # letters, digits, - _ . (at most 80); never reuse an id
title = "SnipeOffice joins SnipeHub"
body = "Plain text, no markup."
link = "https://snipesearch.org/"  # optional, https only
published = "2026-11-21T10:00:00Z" # optional; a future date waits until then
expires = "2026-12-21T00:00:00Z"   # optional; hidden from then on

[[alerts]]
id = "security-2026-11"
title = "Security update"
body = "Update the affected application."
expires = "2026-12-01T00:00:00Z"
```

A row that breaks a rule (missing or bad id, unreadable date, no title and no body) is skipped;
the rest still show. At most 20 of each kind, 64 KiB in all, 4000 characters of text each.

The launcher fetches the file at launch and at most every six hours after, from the pinned host,
with redirects refused, and caches the verified copy. A signature proves who wrote the file, not
when, so give anything time-limited an `expires`: it bounds how long an old copy served again
could show it. An `expires` takes effect at that moment, also in a launcher that stays open.
Removing a row from the published, signed file removes the notice at the next successful fetch;
the user's read and dismissed marks for it are then forgotten.

## Publishing a notice

The source file is `launcher-announcements.toml` in `steve12345585/snipehub-assets`. Nobody signs
by hand: the catalog workflow validates the file, copies it into `published/`, signs it with the
repository secret, verifies the signature against the committed public key, and commits the signed
output.

1. Add a row to `launcher-announcements.toml`. Use `[[announcements]]` for the bell, or
   `[[alerts]]` only for something every user must acknowledge. Give it:
   - a new `id`. Never reuse an id, because read and dismissed marks are kept per id;
   - a `title` and plain-text `body`, in English;
   - an optional HTTPS `link`;
   - an optional `published` time in UTC with a `Z`;
   - an `expires` time for anything time-limited.
2. Run the assets repository validation:

   ```sh
   python3 tools/validate_catalog.py
   ```

3. Commit and push the source change. Once signing is configured, the workflow commits the refreshed
   signed files under `published/`.
4. After the workflow finishes, check the published file against the key built into SnipeHub:

   ```sh
   curl -fsSO https://raw.githubusercontent.com/steve12345585/snipehub-assets/main/published/launcher-announcements.toml
   curl -fsSO https://raw.githubusercontent.com/steve12345585/snipehub-assets/main/published/launcher-announcements.toml.sig
   base64 -d launcher-announcements.toml.sig > notices.sig
   openssl pkeyutl -verify -pubin -rawin -sigfile notices.sig -in launcher-announcements.toml \
     -inkey crates/core/assets/launcher-catalog-public-key.pem
   ```

   Run the verification command from a SnipeHub checkout. It prints `Signature Verified Successfully`.
5. Launchers pick the notice up at their next launch, or within six hours if they are already open.

To change or withdraw a notice, edit or remove its row and publish the same way. Do not change an
announcement's `id` to make users see it again: a new id is a new notice.
