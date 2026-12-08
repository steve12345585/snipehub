# SnipeHub

SnipeHub is an independent downstream launcher maintained by **Snipe Group Limited** for the
**SnipeCreate** application family. It installs, updates and opens suite applications, with an
initial engineering focus on Linux i686 systems that upstream does not ship.

SnipeHub is based on the upstream ArtCraft Launcher source. It is **not** an ArtCraft product,
is not endorsed by upstream, and must not be presented as one. Plain-text provenance is preserved
here and in `ATTRIBUTION.md`/`NOTICE`: SnipeHub is based on ArtCraft Launcher by the ArtCraft team.

Canonical repository: <https://github.com/steve12345585/snipe-hub>

## Project position

We respect and are inspired by the upstream project. Upstream remains the provider of any AI
subscription service; Snipe Group does not operate or support an AI subscription service.

SnipeHub does not remove or "stub out" AI functionality: whether to use those features is the
individual user's choice. The wider compatibility goal is broader than AI. Current photography,
video and creative tools are often unavailable to people who cannot afford current hardware, so
the SnipeCreate ports aim to carry current non-AI features back to those users as well.

## Status

This repository is a proof of the compliant downstream rebrand. It is not yet a release-quality
product repository. During migration the catalog can still present upstream Craft App Suite
releases as third-party entries while each corresponding SnipeCreate application is forked,
rebranded and published through downstream channels.

The update and shared-library dependencies are being moved to downstream-controlled forks before
public release. Do not treat the current tree as a production update source.

The Linux package/binary identity is:

- binary/package: `snipe-hub`
- desktop/application id: `com.snipebrowser.snipe-hub`
- display name: `SnipeHub`

## Building

```sh
cargo check -p snipe-hub-core
cargo check -p snipe-hub-native -p snipe-hub-ui-egui -p snipe-hub
```

Linux packaging is driven by:

```sh
packaging/linux/package.sh
```

For 32-bit x86 package builds, use the existing SnipeOS i686 build environment. The i686 patch
series adds the `linux-i686` asset token, Debian `i386` packaging support and the 32-bit update
notice that points users at the OS package channel.

## Branding and licensing

The upstream code remains under MIT OR Apache-2.0, with upstream copyright and attribution notices
preserved. SnipeHub uses replacement Snipe Group brand assets in `assets/app-icon/`; those brand
assets are not open-source under the MIT/Apache terms. Upstream ArtCraft logos, marks and product
presentation are not used for the distributed SnipeHub identity.

See:

- `ATTRIBUTION.md` for asset and upstream attribution;
- `NOTICE` for preserved upstream notices;
- `LICENSE-MIT` and `LICENSE-APACHE` for the software licences.

Snipe Group Limited, 71–75 Shelton Street, Covent Garden, London, WC2H 9JQ, United Kingdom.
Company number 17158391. D-U-N-S® number 234751138. Project sites: <https://snipebrowser.com> and
<https://snipesearch.org>.
