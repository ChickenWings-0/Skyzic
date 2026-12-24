#!/usr/bin/env bash
# Installs Skyzic for the current user. No administrator rights needed.
#   ./install.sh              install or update
#   ./install.sh --uninstall  remove it (saved lyrics and song timings stay)
#   ./install.sh --to DIR     put the files in DIR instead, for testing or packaging
set -euo pipefail
cd "$(dirname "$(readlink -f "$0")")"
uuid="skyzic@chickenwings-0.github.io"
target="${XDG_DATA_HOME:-$HOME/.local/share}/gnome-shell/extensions/$uuid"

if [[ "${1:-}" == "--uninstall" ]]; then
  gnome-extensions disable "$uuid" 2>/dev/null || true
  gnome-extensions uninstall "$uuid"
  echo "Skyzic is removed."
  exit 0
fi
if [[ "${1:-}" == "--to" ]]; then
  target="${2:?Say which folder to use}"
fi

missing=()
command -v gjs >/dev/null || missing+=(gjs)
command -v parec >/dev/null || missing+=(pulseaudio-utils)
[[ -e /usr/lib64/girepository-1.0/WebKit-6.0.typelib || -n "$(find /usr/lib -name 'WebKit-6.0.typelib' -print -quit 2>/dev/null)" ]] || missing+=(webkitgtk6.0)
if ((${#missing[@]})); then
  echo "Skyzic needs a few packages first: sudo dnf install ${missing[*]}" >&2
  exit 1
fi

# Build the new copy beside the old one, then swap, so a failed install never leaves half of it.
fresh="$target.new"
mkdir -p "$fresh"
cp -r extension/. "$fresh/"
cp -r core stage linux LICENSE "$fresh/"
glib-compile-schemas --strict "$fresh/schemas"
if [[ -d "$target" ]]; then
  mv "$target" "$target.old"
fi
mv "$fresh" "$target"
if [[ -d "$target.old" ]]; then
  rm -r -- "${target:?}.old"
fi

if [[ "${1:-}" == "--to" ]]; then
  exit 0
fi
if gnome-extensions enable "$uuid" 2>/dev/null; then
  echo "Skyzic is installed. If you updated it, log out and back in to load the new version."
else
  # GNOME only notices new extensions at login, so switch it on for then.
  list="$(gsettings get org.gnome.shell enabled-extensions)"
  if [[ "$list" != *"'$uuid'"* ]]; then
    if [[ "$list" == "@as []" || "$list" == "[]" ]]; then list="['$uuid']"; else list="${list%]}, '$uuid']"; fi
    gsettings set org.gnome.shell enabled-extensions "$list"
  fi
  echo "Skyzic is installed. Log out and back in, and it will be running."
fi
