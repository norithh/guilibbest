# guilibbest

Slint, egui, iced, Freya and gpui: startup, memory, snappiness.

## Rules
- allowed from a library: window, input events, rect and text drawing
- not allowed: widgets, layout containers, virtualization, scrolling, text editing
- same spec, window size and stock `cargo build --release` for every lib
- results are never compared across machines

## Apps
1. wayland bar
2. calculator
3. 100k row list with search
4. text editor, 10 MB mixed unicode
5. dashboard, 8 animated charts

## Run
    cargo build --release
    python3 bench/run.py target/release/calc-egui --name egui-calc --machine dough

Needs `sway` and `wtype`. The harness runs apps in its own headless sway, starts them, waits, then clicks and types for 20s. RAM is read before and after.
