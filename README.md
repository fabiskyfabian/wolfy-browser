# Wolfy Browser

Wolfy is a Linux desktop browser project targeting Deepin 25 x86_64.

## Current development direction

The next-generation browser is the **Rust + Chromium Edition** in [wolfy-chromium/](wolfy-chromium/). It uses a Rust application core, a macOS-inspired Slint interface, and Chromium Embedded Framework (CEF) as the planned browser runtime. The initial workspace and UI shell are committed; CEF rendering and process integration are still in development.

### Chromium edition

See [wolfy-chromium/README.md](wolfy-chromium/README.md) for architecture, prerequisites, build instructions, and milestones.

The project uses prebuilt CEF distributions rather than compiling all of Chromium locally. The CEF runtime must be integrated and tested before this edition can be called a usable web browser.

## Legacy edition

The previous Firefox ESR / Gecko implementation is retained in the existing root-level packaging, profile, theme, and extension files. Its Debian build workflow remains available while the Chromium edition is developed.

- Firefox ESR with Wolfy Arctic profile theme.
- Official uBlock Origin distribution.
- Dedicated profile under ~/.config/wolfy/profile.
- Debian package for amd64 / Deepin 25.

## Build pipelines

- .github/workflows/build-deb.yml builds the legacy Firefox Debian package.
- .github/workflows/build-wolfy-chromium.yml checks the Rust Chromium workspace and runs core tests.

A successful CI build checks compilation only; it does not replace runtime testing on Deepin 25.

## Licensing

Wolfy-specific code is MIT licensed. Firefox, Chromium/CEF, uBlock Origin, and other dependencies retain their upstream licenses. See THIRD_PARTY_NOTICES.md and the Chromium edition documentation.
