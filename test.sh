#!/bin/sh
# usage: ./test.sh [RUNS] [MACHINE]    (PUSH=1 to commit+push results)
set -e
cd "$(dirname "$0")"
missing=$(pacman -T curl python sway wtype fontconfig libxkbcommon libglvnd vulkan-icd-loader wayland libx11 || true)
[ -z "$missing" ] || sudo pacman -S --needed --noconfirm $missing
machine=${2:-$(uname -n)}
base=https://github.com/norithh/guilibbest/releases/download/calc-v1
for lib in egui iced slint freya gpui; do
    dir=apps/$lib/calc/target/release
    mkdir -p "$dir"
    curl -fsSL "$base/calc-$lib" -o "$dir/calc-$lib"
    chmod +x "$dir/calc-$lib"
done
./bench.sh "$machine" "${1:-30}"
echo; echo "== results ($machine) =="
python3 - "$machine" <<'P'
import json, sys
from pathlib import Path
print("lib      startup_ms  used_MB  click_ms  clicks  failed")
for n in "egui iced slint freya gpui".split():
    r = json.loads(Path(f"results/{sys.argv[1]}/{n}-calc.json").read_text())
    print(f"{n:8} {r['startup_ms']:10} {r['pss_used_mb']:8} {r['click_ms']:9} {r['clicks_drawn']:7} {r['failed_runs']:6}   {r['renderer']}")
P
if [ -n "$PUSH" ]; then
    git add "results/$machine"
    git diff --cached --quiet || git commit -qm "results from $machine"
    git pull -q --rebase --autostash
    git push -q
fi
