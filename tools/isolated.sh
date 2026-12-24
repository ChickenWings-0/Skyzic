#!/usr/bin/env bash
# Runs a command inside a hidden, throwaway GNOME session, so nothing touches the real desktop.
# Usage: tools/isolated.sh COMMAND [ARGS...]     Shell log: $SKYZIC_TMP/shell.log
set -u
tmp="${SKYZIC_TMP:-$(mktemp -d)}"
mkdir -p "$tmp"/{run,home/.config,home/.local/share,home/.cache}
chmod 700 "$tmp/run"
export SKYZIC_TMP="$tmp"
exec env -u DISPLAY -u WAYLAND_DISPLAY \
  HOME="$tmp/home" XDG_CONFIG_HOME="$tmp/home/.config" XDG_DATA_HOME="$tmp/home/.local/share" \
  XDG_CACHE_HOME="$tmp/home/.cache" XDG_RUNTIME_DIR="$tmp/run" GTK_A11Y=none NO_AT_BRIDGE=1 \
  dbus-run-session -- bash -c '
    gnome-shell --headless --no-x11 --wayland-display skyzic-test \
      --virtual-monitor "${SKYZIC_MONITOR:-2560x1440@240}" >"$SKYZIC_TMP/shell.log" 2>&1 &
    shell=$!
    trap "kill $shell 2>/dev/null" EXIT
    for _ in $(seq 60); do [ -S "$XDG_RUNTIME_DIR/skyzic-test" ] && break; sleep 0.1; done
    sleep 1
    WAYLAND_DISPLAY=skyzic-test GDK_BACKEND=wayland "$@"
  ' isolated "$@" 2> >(grep -vE "dbus-daemon|a11y|^$|goa-daemon|libgoaidentity|xdg-desktop-portal" >&2)
