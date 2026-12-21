#!/bin/sh
# settings live in /config, videos in /videos
export HOME=/config XDG_CONFIG_HOME=/config/xdg/config XDG_DATA_HOME=/config/xdg/data XDG_CACHE_HOME=/config/xdg/cache XDG_RUNTIME_DIR=/tmp/run-app
export GTK_USE_PORTAL=0 LIBGL_ALWAYS_SOFTWARE=1 NO_AT_BRIDGE=1
mkdir -p "$XDG_CONFIG_HOME" "$XDG_DATA_HOME" "$XDG_CACHE_HOME" "$XDG_RUNTIME_DIR"
chmod 700 "$XDG_RUNTIME_DIR"
echo 'XDG_VIDEOS_DIR="/videos"' > "$XDG_CONFIG_HOME/user-dirs.dirs"
mkdir -p "$XDG_CONFIG_HOME/gtk-3.0"
[ -f "$XDG_CONFIG_HOME/gtk-3.0/bookmarks" ] || echo 'file:///videos' > "$XDG_CONFIG_HOME/gtk-3.0/bookmarks"
cd /videos || exit 1
exec dbus-run-session handbrake-modern
