#!/bin/sh
set -e
cd "$(dirname "$0")"
machine=${1:?usage: ./bench.sh MACHINE [RUNS]}
for lib in egui iced slint freya gpui; do
    python3 bench/run.py "apps/$lib/calc/target/release/calc-$lib" --name "$lib-calc" --machine "$machine" --runs "${2:-30}"
done
