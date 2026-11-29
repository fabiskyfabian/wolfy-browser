# Wolfy Browser — Arctic Edition

Firefox ESR-based Linux browser customization for Deepin 25 x86_64. The repository produces a Debian package through GitHub Actions so end users do not compile locally.

## Current implementation status

This repository is an integration scaffold, not a completed browser build. The Firefox binary is downloaded from Mozilla's official distribution, and Wolfy ships a dedicated profile, homepage, theme, and a Rust/WebAssembly adblocking adapter. The browser extension network interception must pass CI and runtime verification before adblocking is described as production-ready.

## Build pipeline

The workflow `.github/workflows/build-deb.yml` checks the Rust adapter, builds WebAssembly, fetches filter lists, downloads the official Firefox ESR Linux x86_64 binary, and packages an amd64 Debian package.

The workflow requires Mozilla AMO unlisted signing credentials:
- `AMO_JWT_ISSUER`
- `AMO_JWT_SECRET`

Create these at https://addons.mozilla.org/developers/addon/api/key/ and store them in the repository's Actions secrets. The workflow must fail closed if signing cannot complete.

## Local development

See scripts and the workflow for the exact build steps. Wolfy-specific files are MIT licensed. Firefox and Brave adblock-rust retain their respective upstream licenses; see `THIRD_PARTY_NOTICES.md`.

## Known limitations

- Initial Rust adapter is an MVP network-filtering bridge.
- Cosmetic filtering, scriptlets, element hiding, filter-list update scheduling, and live-site regression tests are not yet complete.
- Firefox's ESR update and security maintenance strategy needs to be finalized before production release.
- A successful package build is not proof that all browser features or adblocking are correct; install and smoke-test the artifact on Deepin 25.
