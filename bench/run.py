#!/usr/bin/env python3
import argparse, json, os, random, re, shutil, statistics, subprocess, tempfile, threading, time
from pathlib import Path

from pointer import Pointer

ATTACH = re.compile(r"wl_surface[#@](\d+)\.attach\(wl_buffer")
COMMIT = re.compile(r"wl_surface[#@](\d+)\.commit\(")
MODE = re.compile(r"wl_output[#@]\d+\.mode\(\d+, (\d+), (\d+),")
ENTER = re.compile(r"wl_pointer[#@]\d+\.enter\(\d+, wl_surface[#@](\d+), ([\d.]+), ([\d.]+)\)")
SIZES = {"calc": (320, 480), "list": (480, 640)}
MOTION = re.compile(r"wl_pointer[#@]\d+\.motion\(\d+, ([\d.]+), ([\d.]+)\)")
LEAVE = re.compile(r"wl_pointer[#@]\d+\.leave\(")
TICK = os.sysconf("SC_CLK_TCK")


def tree(pid):
    pids = [pid]
    for path in Path(f"/proc/{pid}/task").glob("*/children"):
        for child in path.read_text().split():
            pids += tree(int(child))
    return pids


def pss_kb(pid):
    text = Path(f"/proc/{pid}/smaps_rollup").read_text()
    return int(re.search(r"^Pss:\s+(\d+)", text, re.M)[1])


def cpu_s(pid):
    fields = Path(f"/proc/{pid}/stat").read_text().rsplit(")", 1)[1].split()
    return (int(fields[11]) + int(fields[12])) / TICK


def locate(pointer, out):
    width, height = out["screen"]
    for y in range(40, height, 160):
        for x in range(40, width, 120):
            out.pop("at", None)
            pointer.move(x, y, width, height)
            time.sleep(0.05)
            if "at" in out:
                return x - out["at"][0], y - out["at"][1]
    raise SystemExit("window not found on screen")


def frame_ms(out, action):
    out.pop("first", None)
    start = time.monotonic()
    action()
    time.sleep(0.2)
    return (out["first"] - start) * 1000 if "first" in out else None


def wtype(*args):
    subprocess.run(["wtype", *args], check=True, timeout=5)


def use_list(pointer, out, seconds):
    (width, height), (left, top) = out["screen"], locate(pointer, out)
    pointer.move(left + 240, top + 340, width, height)
    time.sleep(0.1)
    rng = random.Random(1)
    scrolls, keys = [], []
    end = time.monotonic() + seconds
    while time.monotonic() < end:
        for _ in range(5):
            scrolls.append(frame_ms(out, lambda: pointer.scroll(3)))
        # type a word, then clear it
        for key in rng.choice(("amber", "cedar", "0042", "pine")):
            keys.append(frame_ms(out, lambda: wtype(key)))
        keys.append(frame_ms(out, lambda: wtype("-k", "Escape")))
    scrolls, keys = ([ms for ms in found if ms is not None] for found in (scrolls, keys))
    return {
        "scroll_ms": statistics.median(scrolls) if scrolls else None,
        "scrolls_drawn": len(scrolls),
        "key_ms": statistics.median(keys) if keys else None,
        "keys_drawn": len(keys),
    }


def use_calc(pointer, out, seconds):
    (width, height), (left, top) = out["screen"], locate(pointer, out)
    size = SIZES["calc"]
    rng = random.Random(1)
    latencies = []
    end = time.monotonic() + seconds
    while time.monotonic() < end:
        column, row = rng.randrange(4), rng.randrange(4)
        pointer.move(left + (column + 0.5) * size[0] / 4, top + 80 + (row + 0.5) * (size[1] - 80) / 4, width, height)
        time.sleep(0.1)
        out.pop("frame", None)
        clicked = time.monotonic()
        pointer.click()
        time.sleep(0.2)
        if "frame" in out:
            latencies.append((out["frame"] - clicked) * 1000)
        if shutil.which("wtype") and rng.random() < 0.3:
            subprocess.run(["wtype", "-"], input=rng.choice("0123456789+-*="), text=True, timeout=5)
    return {
        "click_ms": statistics.median(latencies) if latencies else None,
        "clicks_drawn": len(latencies),
    }


def run(binary, pointer, use, seconds):
    start = time.monotonic()
    proc = subprocess.Popen(
        [binary], env=os.environ | {"WAYLAND_DEBUG": "1"},
        stdout=subprocess.DEVNULL, stderr=subprocess.PIPE, text=True, errors="replace",
    )
    seen, out = threading.Event(), {}

    def drain():
        attached = set()
        for line in proc.stderr:
            if line.startswith("renderer: "):
                out["renderer"] = line[10:].strip()
            elif match := MODE.search(line):
                out["screen"] = int(match[1]), int(match[2])
            elif match := ENTER.search(line):
                out["inside"] = match[1] in attached
                if out["inside"]:
                    out["at"] = float(match[2]), float(match[3])
            elif LEAVE.search(line):
                out["inside"] = False
            elif match := MOTION.search(line):
                if out.get("inside"):
                    out["at"] = float(match[1]), float(match[2])
            elif match := ATTACH.search(line):
                attached.add(match[1])
            elif (match := COMMIT.search(line)) and match[1] in attached:
                out["frame"] = time.monotonic()
                out.setdefault("first", out["frame"])
                if not seen.is_set():
                    out["startup_ms"] = (out["frame"] - start) * 1000
                    seen.set()

    threading.Thread(target=drain, daemon=True).start()
    try:
        if not seen.wait(20):
            raise SystemExit(f"no frame from {binary}")
        time.sleep(2)
        pids = tree(proc.pid)
        out["pss_idle_mb"] = sum(map(pss_kb, pids)) / 1024
        before = sum(map(cpu_s, pids))
        time.sleep(3)
        out["idle_cpu_pct"] = (sum(map(cpu_s, pids)) - before) / 3 * 100
        out |= use(pointer, out, seconds)
        out["pss_used_mb"] = sum(map(pss_kb, tree(proc.pid))) / 1024
    finally:
        proc.kill()
        proc.wait()
    for key in ("screen", "at", "inside", "frame", "first"):
        out.pop(key, None)
    return out


def headless():
    runtime = Path(os.environ.setdefault("XDG_RUNTIME_DIR", tempfile.mkdtemp()))
    before = set(runtime.glob("wayland-*"))
    config = Path(tempfile.mkstemp()[1])
    config.write_text('for_window [app_id=".*"] floating enable\n')
    env = os.environ | {"WLR_BACKENDS": "headless", "WLR_LIBINPUT_NO_DEVICES": "1"}
    env.pop("WAYLAND_DISPLAY", None)
    if not Path("/dev/dri").exists():
        env["WLR_RENDERER"] = "pixman"
    options = {"env": env, "stdout": subprocess.DEVNULL, "stderr": subprocess.DEVNULL}
    try:
        sway = subprocess.Popen(["sway", "--unsupported-gpu", "-c", config], **options)
    except PermissionError:
        # containers refuse binaries with file capabilities, a copy has none
        copy = shutil.copy(shutil.which("sway"), tempfile.mkdtemp())
        sway = subprocess.Popen([copy, "--unsupported-gpu", "-c", config], **options)
    for _ in range(100):
        time.sleep(0.1)
        if new := [p for p in set(runtime.glob("wayland-*")) - before if p.suffix != ".lock"]:
            os.environ["WAYLAND_DISPLAY"] = new[0].name
            return sway
    sway.kill()
    raise SystemExit("sway did not start")


def main():
    args = argparse.ArgumentParser()
    args.add_argument("binary")
    args.add_argument("--name", required=True)
    args.add_argument("--machine", required=True)
    args.add_argument("--runs", type=int, default=30)
    args.add_argument("--use-seconds", type=float, default=20)
    args = args.parse_args()

    use = use_list if args.name.endswith("-list") else use_calc
    sway = headless()
    try:
        pointer = Pointer()
        runs, failed = [], 0
        for _ in range(args.runs):
            # sway has no keymap once a typing wtype exits, and gpui panics without one
            holder = subprocess.Popen(["wtype", "-k", "Shift_L", "-s", "600000"])
            time.sleep(0.5)
            try:
                runs.append(run(args.binary, pointer, use, args.use_seconds))
            except (SystemExit, OSError, KeyError) as error:
                print("run failed:", error)
                failed += 1
            finally:
                holder.kill()
                holder.wait()
    finally:
        sway.terminate()

    result = {"name": args.name, "machine": args.machine, "renderer": runs[0].get("renderer"), "failed_runs": failed}
    for key in runs[0]:
        if key != "renderer":
            values = [r[key] for r in runs if r[key] is not None]
            result[key] = round(statistics.median(values), 2) if values else None
    result["binary_mb"] = round(os.path.getsize(args.binary) / 1e6, 2)
    result["runs"] = runs
    path = Path(__file__).parent.parent / "results" / args.machine / f"{args.name}.json"
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(result, indent=1) + "\n")
    print({k: v for k, v in result.items() if k != "runs"})


if __name__ == "__main__":
    main()
