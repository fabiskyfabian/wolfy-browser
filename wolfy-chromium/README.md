# Wolfy Browser — Chromium Edition

A native Linux desktop browser project with a Rust application core, a macOS-inspired interface, and Chromium Embedded Framework (CEF) as the planned browser runtime.

> Status: Phase 0.1 — workspace, browser-state model, and UI shell. The CEF runtime is not yet connected; this first milestone deliberately does not pretend that the shell can render websites.

## Architecture

- **wolfy-core** — tab/session state and navigation model.
- **wolfy-engine** — browser-engine boundary and CEF integration feature.
- **wolfy-app** — Slint desktop UI and application entry point.
- **CEF** — Chromium/Blink/V8 runtime, integrated through the Rust `cef` bindings.
- **Linux** — X11 and Wayland target; CEF off-screen rendering is the intended bridge into the custom browser chrome.

The UI and engine are separated so the browser chrome can evolve without tying browser state to CEF callbacks.

## Build the UI shell

On Debian 12 / Deepin 25 x86_64, install the Rust stable toolchain and native build prerequisites:

```bash
sudo apt update
sudo apt install -y build-essential pkg-config cmake libxkbcommon-dev libwayland-dev libx11-dev libxcb1-dev libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev libfontconfig1-dev libfreetype6-dev libgl1-mesa-dev
cd wolfy-chromium
cargo check --workspace
cargo run -p wolfy-app
```

## Chromium runtime

CEF is intentionally an optional feature during the UI bootstrap. The next integration milestone will pin a CEF binary distribution to a Chromium release, wire its subprocess/resource layout, then connect CEF off-screen rendering and input events to the application window. Do not enable `cef-runtime` until that adapter is implemented.

We use prebuilt CEF binaries rather than compiling Chromium from source. CEF binary distributions include the runtime libraries and resources needed by embedding applications. See the upstream CEF documentation and the Rust bindings project before updating the pinned version.

## Milestones

1. [x] Rust workspace and browser state model.
2. [x] macOS-inspired desktop shell.
3. [ ] CEF bootstrap, subprocess, and resource packaging.
4. [ ] CEF off-screen rendering, keyboard, mouse, and resize integration.
5. [ ] Multi-tab engine lifecycle and popup handling.
6. [ ] History, bookmarks, downloads, profiles, and permissions.
7. [ ] Debian packaging and runtime testing on Deepin 25.

## Licensing

Wolfy-specific code is MIT licensed. Chromium/CEF and Rust dependencies retain their respective upstream licenses. Ship the CEF license and third-party notices with release packages.
