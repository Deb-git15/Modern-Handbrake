#!/bin/bash
# Puts the built app into a folder tree the way a package installs it: install.sh BINARY DESTINATION
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd)
bin=$1 to=$2
lib=$to/usr/lib/handbrake-modern
install -Dm755 "$bin" "$lib/handbrake-modern"
install -m644 "$root"/{app.html,en.js,font.woff2,font-ext.woff2} "$lib/"
install -d "$to/usr/bin"
ln -sf ../lib/handbrake-modern/handbrake-modern "$to/usr/bin/handbrake-modern"
install -Dm644 "$root/linux/handbrake-modern.desktop" "$to/usr/share/applications/handbrake-modern.desktop"
for s in 16 32 48 256; do
  install -Dm644 "$root/linux/icon-$s.png" "$to/usr/share/icons/hicolor/${s}x$s/apps/handbrake-modern.png"
done
