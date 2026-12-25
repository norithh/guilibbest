#!/bin/sh
set -e
cd "$(dirname "$0")"
for app in apps/*/*/; do
    (cd "$app" && cargo build --release)
done
