#!/bin/bash
# Builds the .deb. Run it on Debian 12 so that it also works on everything newer; needs Rust from rustup.
# Debian has an older engine and there is no official Linux build of HandBrakeCLI, so the same version as on Windows is built from the official source.
# Packages: build-essential pkg-config curl libwebkit2gtk-4.1-dev libgtk-3-dev autoconf automake libtool libtool-bin cmake meson nasm ninja-build
#   patch python3 git m4 clang libass-dev libbz2-dev libfontconfig-dev libfreetype-dev libfribidi-dev libharfbuzz-dev libjansson-dev liblzma-dev
#   libmp3lame-dev libnuma-dev libogg-dev libopus-dev libspeex-dev libtheora-dev libturbojpeg0-dev libvorbis-dev libx264-dev libxml2-dev
#   libvpx-dev zlib1g-dev libva-dev libdrm-dev
set -euo pipefail
cd "$(dirname "$0")/.."
engine=1.11.2
sha=12b046350f2422dc28783ff94229aff4ba5fe5e683431e057355d36163b2593a
target=${CARGO_TARGET_DIR:-$PWD/target}
work=${WORK:-$target/engine} # the engine does not build in a folder with a space in its name
mkdir -p "$work"

if [ ! -x "$work/HandBrake-$engine/build/HandBrakeCLI" ]; then
  curl -fL -o "$work/source.tar.bz2" "https://github.com/HandBrake/HandBrake/releases/download/$engine/HandBrake-$engine-source.tar.bz2"
  echo "$sha  $work/source.tar.bz2" | sha256sum -c
  tar -C "$work" -xf "$work/source.tar.bz2"
  # x264 and vpx change their names with every Debian, so they go inside: the linker takes the static ones when it sees no others
  mkdir -p "$work/static"
  for l in x264 vpx; do cp "/usr/lib/x86_64-linux-gnu/lib$l.a" "$work/static/"; done
  (cd "$work/HandBrake-$engine" && LDFLAGS="-L$work/static" ./configure --disable-gtk --enable-nvenc --enable-x265 --enable-numa --launch-jobs="$(nproc)" --launch)
fi

cargo build --release --locked
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml)
root=$(mktemp -d)
trap 'rm -rf "$root"' EXIT
chmod 755 "$root"
linux/install.sh "$target/release/handbrake-modern" "$root"
install -s -m755 "$work/HandBrake-$engine/build/HandBrakeCLI" "$root/usr/lib/handbrake-modern/HandBrakeCLI"
if ldd "$root/usr/lib/handbrake-modern/HandBrakeCLI" | grep -E 'libx264|libvpx'; then echo 'The engine depends on x264 or vpx of this Debian' >&2; exit 1; fi
doc=$root/usr/share/doc/handbrake-modern
install -Dm644 LICENSE "$doc/copyright"
printf '\nThe engine is the unmodified HandBrakeCLI %s (GPL 2), source: https://github.com/HandBrake/HandBrake/releases/tag/%s\n' $engine $engine >> "$doc/copyright"

# dependencies are read from the programs
mkdir -p "$root/debian" "$root/DEBIAN"
printf 'Source: handbrake-modern\nPackage: handbrake-modern\nArchitecture: amd64\n' > "$root/debian/control"
depends=$(cd "$root" && dpkg-shlibdeps -O usr/lib/handbrake-modern/handbrake-modern usr/lib/handbrake-modern/HandBrakeCLI | sed 's/^shlibs:Depends=//')
rm -r "$root/debian"
cat > "$root/DEBIAN/control" <<C
Package: handbrake-modern
Version: $version
Architecture: amd64
Maintainer: Deb-git15 <Deb-git15@users.noreply.github.com>
Installed-Size: $(du -sk "$root/usr" | cut -f1)
Depends: $depends
Suggests: libdvdcss2
Section: video
Priority: optional
Homepage: https://github.com/Deb-git15/Modern-Handbrake
Description: Modern video conversion with the HandBrake engine
 Converts videos to AV1, H.265, H.264 and VP9, also on the graphics card,
 with a queue that works on several videos at once.
C
mkdir -p bin/dist
dpkg-deb --root-owner-group -Zxz --build "$root" "bin/dist/handbrake-modern_${version}_amd64.deb"
