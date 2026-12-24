#!/usr/bin/env bash
# Runs a test against a real GNOME Shell with Skyzic installed, fully apart from your desktop:
# its own home, settings, message bus and sound server, with no access to audio hardware.
# Usage: tests/rig/run.sh TEST.py        Keeps logs and screenshots in $RIG (printed at the start).
set -eu
repo="$(cd "$(dirname "$0")/../.." && pwd)"
export REPO="$repo" RIG="${RIG:-$(mktemp -d)}"
export PORT="${PORT:-$((20000 + RANDOM % 20000))}"
test="$(readlink -f "$1")"
echo "rig: $RIG"
mkdir -p "$RIG"/{run,shots,home/.config/{pipewire/pipewire.conf.d,wireplumber/wireplumber.conf.d},home/.local/share/gnome-shell/extensions,home/.cache}
chmod 700 "$RIG/run"
"$repo/install.sh" --to "$RIG/home/.local/share/gnome-shell/extensions/skyzic@chickenwings-0.github.io"

# One pretend speaker, and nothing real.
cat > "$RIG/home/.config/pipewire/pipewire.conf.d/speaker.conf" <<'CONF'
context.objects = [ { factory = adapter args = { factory.name = support.null-audio-sink node.name = test-speaker
  media.class = Audio/Sink object.linger = true audio.position = [ FL FR ] monitor.channel-volumes = true } } ]
CONF
cat > "$RIG/home/.config/wireplumber/wireplumber.conf.d/no-hardware.conf" <<'CONF'
wireplumber.profiles = { main = { hardware.audio = disabled hardware.bluetooth = disabled hardware.video-capture = disabled
  monitor.alsa = disabled monitor.alsa-midi = disabled monitor.bluez = disabled monitor.bluez-midi = disabled
  monitor.v4l2 = disabled monitor.libcamera = disabled } }
CONF

code=0
env -u DISPLAY -u WAYLAND_DISPLAY -u PULSE_SERVER -u PIPEWIRE_REMOTE HOME="$RIG/home" XDG_CONFIG_HOME="$RIG/home/.config" \
  XDG_DATA_HOME="$RIG/home/.local/share" XDG_CACHE_HOME="$RIG/home/.cache" XDG_STATE_HOME="$RIG/home/.state" XDG_RUNTIME_DIR="$RIG/run" \
  GTK_A11Y=none NO_AT_BRIDGE=1 SKYZIC_LYRICS_API="http://127.0.0.1:$PORT/api" SKYZIC_REPORT="$RIG/stage" \
  dbus-run-session -- bash -c '
    pids=(); trap "kill \${pids[@]} 2>/dev/null || true" EXIT
    nobus="env DBUS_SYSTEM_BUS_ADDRESS=unix:path=$RIG/none"
    $nobus pipewire >"$RIG/pipewire.log" 2>&1 & pids+=($!)
    for _ in $(seq 50); do [ -S "$XDG_RUNTIME_DIR/pipewire-0" ] && break; sleep 0.1; done
    $nobus wireplumber >"$RIG/wireplumber.log" 2>&1 & pids+=($!)
    $nobus pipewire-pulse >"$RIG/pulse.log" 2>&1 & pids+=($!)
    python3 "$REPO/tests/rig/lyrics-server.py" "$PORT" "$RIG/lyrics-requests.log" >"$RIG/lyrics.log" 2>&1 & pids+=($!)
    gsettings set org.gnome.shell enabled-extensions "[\"skyzic@chickenwings-0.github.io\"]"
    gsettings set org.gnome.shell welcome-dialog-last-shown-version 999
    gsettings set org.gnome.desktop.interface enable-animations true
    gnome-shell --headless --no-x11 --unsafe-mode --wayland-display skyzic-test \
      $(for m in ${MONITORS:-2560x1440@240}; do echo --virtual-monitor $m; done) >"$RIG/shell.log" 2>&1 & pids+=($!)
    for _ in $(seq 100); do [ -S "$XDG_RUNTIME_DIR/skyzic-test" ] && break; sleep 0.1; done
    export WAYLAND_DISPLAY=skyzic-test GDK_BACKEND=wayland
    timeout "${LIMIT:-55}" python3 "$1"
  ' rig "$test" 2>"$RIG/stderr.log" || code=$?
# Read the whole log, shutting down included.
if grep -qE '^#[0-9]+ .*skyzic@' "$RIG/shell.log"; then
  echo "  FAIL  GNOME Shell logged errors from Skyzic:"
  grep -B3 -m3 -E '^#0 .*skyzic@' "$RIG/shell.log" | cut -c1-220
  code=1
fi
exit $code
