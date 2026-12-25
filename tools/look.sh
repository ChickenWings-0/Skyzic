#!/usr/bin/env bash
# Shows styles fullscreen on your own screen with made-up songs, one after another, and
# reports how smoothly they ran. Press any letter key to move on.
#   tools/look.sh [STYLE ...]     such as: tools/look.sh riot helium
set -euo pipefail
cd "$(dirname "$(readlink -f "$0")")/.."
copy="$(mktemp -d)"
trap 'rm -r -- "${copy:?}"' EXIT
./install.sh --to "$copy/skyzic"
for style in "${@:-afterglow chrome eclipse riot overdrive encore helium darkroom pulse}"; do
  for name in $style; do
    gjs -m "$copy/skyzic/linux/stage.js" --demo="$name" --report="$copy/$name" 2>/dev/null || true
    [[ -s "$copy/$name.0" ]] && python3 - "$name" "$copy/$name.0" <<'PY'
import json, sys
g = json.load(open(sys.argv[2])).get("gaps")
if g:
    print(f"{sys.argv[1]}: about {1000 / g['mean']:.0f} frames a second; 99 of 100 frames within {g['p99']} ms; slowest {g['worst']} ms ({g['frames']} frames)")
PY
  done
done
