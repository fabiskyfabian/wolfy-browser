# Wolfy Native

Rust-first Linux browser prototype using GTK4, Libadwaita, and the system WebKitGTK 6.0 runtime.

## Scope

This prototype deliberately starts with a real embedded WebKit view and basic navigation:

- Native GTK4 / Libadwaita window
- WebKitGTK 6.0 rendering through the `webkit6` Rust bindings
- Address bar with URL and search normalization
- Back, forward, and reload controls
- System WebKitGTK runtime (not bundled)

No browser extensions are planned. Browser capabilities such as ad/tracker blocking, reader mode, downloads, permissions, and privacy controls will be implemented as native Wolfy features in later milestones.

## Deepin 25 / Debian prerequisites

```bash
sudo apt update
sudo apt install -y build-essential pkg-config rustc cargo \
  libgtk-4-dev libadwaita-1-dev libwebkitgtk-6.0-dev
```

Use a current stable Rust toolchain (edition 2024).

## Build and run

```bash
cd wolfy-native
cargo check --workspace
cargo run -p wolfy-app
```

The application links against the system GTK4, Libadwaita, and WebKitGTK libraries. The runtime versions available on the target distribution must satisfy the selected WebKitGTK 6.0 API.

## Current limitations

This is the first rendering prototype, not a production browser. It does not yet include tab management, persistent profiles, downloads, certificate UI, permission prompts, ad blocking, or hardened process policy. Do not use it as a security boundary or for sensitive browsing until those features are implemented and reviewed.
