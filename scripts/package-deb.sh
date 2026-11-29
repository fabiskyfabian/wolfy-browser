#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
BIN_DIR="${1:-}"
EXTENSION_XPI="${2:-}"
NEWTAB_XPI="${3:-}"
if [[ -z "$BIN_DIR" || ! -x "$BIN_DIR/firefox" || -z "$EXTENSION_XPI" || ! -s "$EXTENSION_XPI" || -z "$NEWTAB_XPI" || ! -s "$NEWTAB_XPI" ]]; then
  echo "Usage: bash $0 /path/to/firefox-esr /path/to/ublock-origin.xpi /path/to/wolfy-home.xpi" >&2
  exit 2
fi
ARCH="$(dpkg --print-architecture)"
[[ "$ARCH" == amd64 ]] || { echo "Target must be amd64; detected $ARCH" >&2; exit 2; }
VERSION="${WOLFY_VERSION:-0.1.0}"
PKG="$ROOT/build/wolfy_${VERSION}_${ARCH}"
rm -rf "$PKG"
mkdir -p "$PKG/opt/wolfy/lib/distribution/extensions" "$PKG/opt/wolfy/share/wolfy/homepage"   "$PKG/opt/wolfy/share/wolfy/profile-default/chrome" "$PKG/usr/bin"   "$PKG/usr/share/applications" "$PKG/usr/share/icons/hicolor/scalable/apps" "$PKG/DEBIAN"
cp -a "$BIN_DIR/." "$PKG/opt/wolfy/lib/"
cp -a "$ROOT/homepage/." "$PKG/opt/wolfy/share/wolfy/homepage/"
cp "$ROOT/theme/user.js" "$PKG/opt/wolfy/share/wolfy/profile-default/user.js"
cp "$ROOT/theme/userChrome.css" "$PKG/opt/wolfy/share/wolfy/profile-default/chrome/userChrome.css"
# Firefox installs signed XPIs from distribution/extensions at first run.
cp "$EXTENSION_XPI" "$PKG/opt/wolfy/lib/distribution/extensions/uBlock0@raymondhill.net.xpi"
cp "$NEWTAB_XPI" "$PKG/opt/wolfy/lib/distribution/extensions/wolfy-home@wolfy-browser.local.xpi"
cp "$ROOT/branding/icons/wolfy.svg" "$PKG/usr/share/icons/hicolor/scalable/apps/wolfy.svg"
cat > "$PKG/usr/bin/wolfy" <<'LAUNCH'
#!/bin/sh
set -eu
PROFILE="${XDG_CONFIG_HOME:-$HOME/.config}/wolfy/profile"
if [ ! -d "$PROFILE" ]; then
  mkdir -p "$PROFILE/chrome"
  cp -a /opt/wolfy/share/wolfy/profile-default/. "$PROFILE/"
else
  mkdir -p "$PROFILE/chrome"
  # Refresh Wolfy-managed defaults and chrome styling on package upgrades.
  cp /opt/wolfy/share/wolfy/profile-default/user.js "$PROFILE/user.js"
  cp /opt/wolfy/share/wolfy/profile-default/chrome/userChrome.css "$PROFILE/chrome/userChrome.css"
fi
exec /opt/wolfy/lib/firefox --no-remote --profile "$PROFILE" "$@"
LAUNCH
chmod 0755 "$PKG/usr/bin/wolfy"
cat > "$PKG/usr/share/applications/wolfy.desktop" <<'DESKTOP'
[Desktop Entry]
Name=Wolfy Browser
Comment=Firefox ESR with Wolfy Arctic New Tab and uBlock Origin
Exec=/usr/bin/wolfy %u
Icon=wolfy
Terminal=false
Type=Application
Categories=Network;WebBrowser;
StartupNotify=true
MimeType=text/html;application/xhtml+xml;x-scheme-handler/http;x-scheme-handler/https;
DESKTOP
cat > "$PKG/DEBIAN/control" <<CONTROL
Package: wolfy-browser
Version: $VERSION
Section: web
Priority: optional
Architecture: amd64
Maintainer: Wolfy Browser contributors
Depends: ca-certificates, libgtk-3-0 | libgtk-3-0t64, libdbus-glib-1-2, libxt6, libasound2 | libasound2t64, libnss3, libx11-xcb1, libxcomposite1, libxdamage1, libxrandr2, libgbm1
Description: Wolfy private Firefox ESR browser
 Wolfy Arctic is a Firefox ESR based browser with the official
 Mozilla-signed uBlock Origin extension bundled.
CONTROL
cat > "$PKG/DEBIAN/postinst" <<'POST'
#!/bin/sh
set -e
update-desktop-database -q >/dev/null 2>&1 || true
update-mime-database /usr/share/mime >/dev/null 2>&1 || true
exit 0
POST
chmod 0755 "$PKG/DEBIAN/postinst"
mkdir -p "$ROOT/dist"
dpkg-deb --build --root-owner-group "$PKG" "$ROOT/dist/wolfy-browser_${VERSION}_${ARCH}.deb"
echo "Created: $ROOT/dist/wolfy-browser_${VERSION}_${ARCH}.deb"
