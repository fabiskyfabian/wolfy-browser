# Wolfy Browser — Arctic Edition

Firefox ESR-based Linux browser customization for Deepin 25 x86_64. The Debian package is built by GitHub Actions; end users do not compile locally.

## Release build

The workflow downloads the official Mozilla Firefox ESR Linux x86_64 binary and the official Mozilla Add-ons listing for uBlock Origin, verifies the XPI archive, then bundles both with Wolfy's dedicated profile, homepage, theme, and Debian launcher.

No Mozilla AMO API credentials or custom extension signing are required. uBlock Origin is installed as a Mozilla-signed extension from its official add-ons distribution endpoint.

## Current scope

- Firefox ESR / Gecko engine.
- Wolfy Arctic profile theme and custom homepage.
- Official uBlock Origin extension bundled through Firefox's distribution/extensions mechanism.
- Dedicated Wolfy profile under `~/.config/wolfy/profile`.
- Debian package for amd64 / Deepin 25.

## Build and verification

Pushes to `main` trigger GitHub Actions. The artifact is published as `wolfy-browser-amd64-deb` once the package build and inspection steps pass. A successful package build does not replace runtime testing on Deepin 25.

## Privacy and limitations

Wolfy-specific preferences disable Mozilla telemetry uploads and enable Firefox tracking protection and HTTPS-only mode. Firefox updates still need a defined maintenance strategy; the included Firefox build is a snapshot from the build date. The user's browser profile is separate from the system Firefox profile.

## Licensing

Wolfy-specific files are MIT licensed. Firefox and uBlock Origin remain under their upstream licenses and terms. See `THIRD_PARTY_NOTICES.md`.
