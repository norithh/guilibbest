#!/bin/sh
set -e
cd "$(dirname "$0")"
machine=${1:?usage: ./bench.sh MACHINE [RUNS]}
for lib in egui iced slint freya gpui; do
    for app in calc list; do
        python3 bench/run.py "apps/$lib/$app/target/release/$app-$lib" --name "$lib-$app" --machine "$machine" --runs "${2:-30}"
    done
done
