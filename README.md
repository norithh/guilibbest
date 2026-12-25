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
On any glibc Arch x86_64 machine, no build, no login:

    git clone https://github.com/norithh/guilibbest && guilibbest/test.sh

`test.sh [RUNS] [MACHINE]` installs missing packages, downloads the release binaries, runs the benchmark and prints a summary. `PUSH=1 ./test.sh` also commits and pushes `results/<hostname>/` (needs write access).

After a code change: `./build.sh`, then upload a new release.

Needs `sway` and `wtype`. The harness runs apps in its own headless sway, starts them, waits, then clicks and types for 20s. RAM is read before and after.

## Results

Results are grouped by hardware. Numbers are only comparable inside a group, never across groups or machines.

### No GPU (software rendering)

dough, container with llvmpipe, 10 runs, median.

| library | startup ms | idle MB | used MB | idle CPU % | click ms | clicks drawn | binary MB | failed runs |
|---|---|---|---|---|---|---|---|---|
| egui | 74.8 | 81.06 | 81.24 | 0.0 | 19.62 | 66.0 | 28.59 | 0 |
| iced | 109.14 | 86.12 | 87.41 | 0.0 | 3.44 | 66.0 | 22.22 | 0 |
| slint | 69.37 | 78.62 | 78.39 | 0.0 | 1.71 | 47.0 | 27.86 | 0 |
| freya | 73.25 | 76.23 | 75.69 | 0.0 | 1.69 | 47.0 | 35.47 | 0 |
| gpui | 161.84 | 99.47 | 99.22 | 0.0 | 1.44 | 66.0 | 37.16 | 0 |

Notes:
- software rendering (llvmpipe) in a container, not a real GPU
- slint and freya drew 47 clicks, the others 66 (unexplained yet)
- freya's binary is big because it links Skia statically; stripping takes it from 35.5 to 28.5 MB (all binaries are stock unstripped release builds)

### Integrated GPU

fridge, Intel HD Graphics 400 (Braswell), 3 runs, real display stack under sway.

| library | startup ms | idle MB | used MB | idle CPU % | click ms | clicks drawn | binary MB | failed runs |
|---|---|---|---|---|---|---|---|---|
| egui | 844.32 | 51.2 | 51.55 | 0.0 | 25.75 | 65 | 28.59 | 0 |
| iced | 371.42 | 42.86 | 44.85 | 0.0 | 6.06 | 65 | 22.22 | 0 |
| slint | 1104.24 | 50.98 | 51.05 | 0.0 | 11.18 | 45 | 27.86 | 0 |
| freya | 839.88 | 28.55 | 28.67 | 0.0 | 9.77 | 45 | 35.47 | 0 |
| gpui | 914.0 | 52.14 | 52.62 | 0.0 | 5.43 | 65 | 37.16 | 0 |

Notes:
- egui and gpui report the Intel iGPU as their renderer; iced, slint and freya don't print one, so their renderer is unconfirmed
- slint and freya drew 45 clicks, the others 65 (same gap as on dough)
- only 3 runs, so treat small differences as noise

### Dedicated GPU

No results yet. Run `./test.sh` on a machine with a discrete GPU and open a PR with `results/<hostname>/`.

## Google Colab (untested)

Colab is Ubuntu, so run the Arch binaries inside an Arch chroot: see `colab.sh` and run `!bash colab.sh 10` in a cell after downloading it.
