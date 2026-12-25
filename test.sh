#!/bin/sh
# usage: ./test.sh [RUNS] [MACHINE]
set -e
cd "$(dirname "$0")"
missing=$(pacman -T git github-cli python sway wtype fontconfig libxkbcommon libglvnd vulkan-icd-loader wayland libx11 || true)
[ -z "$missing" ] || sudo pacman -S --needed $missing
machine=${2:-$(uname -n)}
for lib in egui iced slint freya gpui; do
    dir=apps/$lib/calc/target/release
    gh release download calc-v1 -p "calc-$lib" -D "$dir" --clobber
    chmod +x "$dir/calc-$lib"
done
./bench.sh "$machine" "${1:-30}"
git add "results/$machine" 2>/dev/null || true
git diff --cached --quiet || git commit -qm "results from $machine"
git pull -q --rebase --autostash
git push -q
