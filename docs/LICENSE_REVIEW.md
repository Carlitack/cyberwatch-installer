# License and branding review

## Confirmed notices

- `LICENSE`: original iLoader MIT notice, copyright (c) 2025 nab138; retained intact.
- `LICENSE-BRANDING`: original name/logo conditions, copyright (C) 2026 nab138;
  retained intact. It permits compliant branding use and does not require a
  derivative to retain the iLoader product name.
- WatchBridge uses its own product name/icon. README and UI explicitly link to
  upstream and state that this is an independent community derivative.
- `vendor/isideload/LICENSE` and `PROVENANCE.md` remain intact.
- xtool's MIT copyright/permission notice is reproduced in THIRD_PARTY_NOTICES.md.
- Python/pymobiledevice3 is not copied or bundled with this native implementation.

## Signing library

Up to 1.1.0 the signing library came from a Git revision of `nab138/apple-crates`
(`5da0b8df`) whose manifest declared no license. Since 1.2.0 the author's published
crate is used instead: [`apple-codesign-quick` 0.2.1](https://crates.io/crates/apple-codesign-quick/0.2.1),
which declares **MPL-2.0**. It is used unmodified; its source is available from
crates.io. The rest of the application stays under MIT.

## Build-time inventory

`Collect-Licenses.py` collects declared package licenses, repository references,
authors, and actual license/notice files from installed dependencies. Missing
license declarations/texts are listed in `inventory.json`; the tool never invents
permission or silently relabels a dependency as MIT. The archive is supporting
review material, not an assertion that every dependency is cleared for release.
