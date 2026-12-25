#!/usr/bin/env python3
import argparse, json, os, re, statistics, subprocess, tempfile, threading, time
from pathlib import Path

ATTACH = re.compile(r"wl_surface[#@](\d+)\.attach\(wl_buffer")
COMMIT = re.compile(r"wl_surface[#@](\d+)\.commit\(")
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


def run(binary):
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
            elif match := ATTACH.search(line):
                attached.add(match[1])
            elif not seen.is_set() and (match := COMMIT.search(line)) and match[1] in attached:
                out["startup_ms"] = (time.monotonic() - start) * 1000
                seen.set()

    threading.Thread(target=drain, daemon=True).start()
    try:
        if not seen.wait(20):
            raise SystemExit(f"no frame from {binary}")
        time.sleep(2)
        pids = tree(proc.pid)
        out["pss_mb"] = sum(map(pss_kb, pids)) / 1024
        before = sum(map(cpu_s, pids))
        time.sleep(3)
        out["idle_cpu_pct"] = (sum(map(cpu_s, pids)) - before) / 3 * 100
    finally:
        proc.kill()
        proc.wait()
    return out


def headless():
    runtime = Path(os.environ.setdefault("XDG_RUNTIME_DIR", tempfile.mkdtemp()))
    before = set(runtime.glob("wayland-*"))
    config = Path(tempfile.mkstemp()[1])
    config.write_text('for_window [app_id=".*"] floating enable\n')
    sway = subprocess.Popen(
        ["sway", "-c", config],
        env=os.environ | {"WLR_BACKENDS": "headless", "WLR_LIBINPUT_NO_DEVICES": "1", "WLR_RENDERER": "pixman"},
        stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
    )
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
    args = args.parse_args()

    sway = None if os.environ.get("WAYLAND_DISPLAY") else headless()
    try:
        runs = [run(args.binary) for _ in range(args.runs)]
    finally:
        if sway:
            sway.terminate()

    result = {"name": args.name, "machine": args.machine, "renderer": runs[0].get("renderer")}
    for key in ("startup_ms", "pss_mb", "idle_cpu_pct"):
        result[key] = round(statistics.median(r[key] for r in runs), 2)
    result["binary_mb"] = round(os.path.getsize(args.binary) / 1e6, 2)
    result["runs"] = runs
    path = Path(__file__).parent.parent / "results" / args.machine / f"{args.name}.json"
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(result, indent=1) + "\n")
    print({k: v for k, v in result.items() if k != "runs"})


main()
