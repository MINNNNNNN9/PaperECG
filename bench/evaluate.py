"""Round-trip held-out PTB-XL signals through independently rendered paper layouts."""
import argparse
from concurrent.futures import ProcessPoolExecutor
import csv
import io
import json
from pathlib import Path
import struct
import subprocess
import time

import numpy as np
from PIL import Image, ImageDraw, ImageFont
from data import NAMES, load, records

# Number of primary rows, pixels/mm, row height in mm, trailing rhythm strips,
# JPEG compression, scanner tilt. The first four conditions date from v0.2.0.
CASES = {"3x4": (3, 10, 36, 0, False, False), "6x2": (6, 8, 28, 0, False, False),
         "12x1": (12, 8, 21, 0, False, False), "3x4-jpeg": (3, 7, 32, 1, True, False),
         "3x4-3r": (3, 8, 28, 3, False, False), "3x4-tilt": (3, 10, 36, 0, False, True),
         "6x2-tilt": (6, 8, 28, 0, False, True), "12x1-tilt": (12, 8, 21, 0, False, True)}
RHYTHM = [1, 6, 10]  # II, V1, V5
MAX_TILT = 3.0


def render(signal, case, seed):
    n, ppm, height, rhythm, jpeg, tilt = CASES[case]
    rng = np.random.default_rng(seed)
    cols = 12 // n
    left, top, right, bottom = (rng.integers(3, 14, 4) * ppm).tolist()
    top += 8 * ppm
    width = ppm * 250
    block = height * ppm
    w, h = width + left + right, top + (n + rhythm) * block + bottom
    img = Image.new("RGB", (w, h), (255, 253, 250))
    pen = ImageDraw.Draw(img)
    for i in range(0, max(w, h), ppm):
        color = "#e78989" if i % (5 * ppm) == 0 else "#f6c7c8"
        pen.line((0, i, w, i), fill=color)
        pen.line((i, 0, i, h), fill=color)
    font = ImageFont.load_default(size=3*ppm)
    pen.text((left, ppm), "ECG    25 mm/s    10 mm/mV", fill="black", font=font)
    # Render each original time sample (500 Hz) in paper coordinates.
    # Draw directly on a common page so tall deflections can cross boundaries.
    for j in range(12+rhythm):
        r, c = (j % n, j // n) if j < 12 else (n + j - 12, 0)
        lead = j if j < 12 else RHYTHM[j-12]
        start = c * 5000 // cols
        stop = (c+1) * 5000 // cols if j < 12 else 5000
        x0 = left + round(c * width / cols)
        x1 = left + round((c+1) * width / cols) if j < 12 else left + width
        y0 = top + r * block
        pen.text((x0+ppm, y0+ppm), NAMES[lead], fill="#1c2129", font=font)
        x = np.minimum(x1-1, left + np.rint(np.arange(start, stop)*ppm/20)).astype(int)
        y = np.rint(y0 + block/2 - signal[start:stop, lead]*10*ppm).astype(int)
        pen.line(list(zip(x.tolist(), y.tolist())), fill="#222126", width=2, joint="curve")
    if tilt:
        # Uniform in +/-3 degrees. A separate generator keeps margins unchanged.
        angle = np.random.default_rng([seed, n]).uniform(-MAX_TILT, MAX_TILT)
        img = img.rotate(angle, Image.Resampling.BICUBIC, expand=True, fillcolor=(255, 253, 250))
    if jpeg:
        file = io.BytesIO()
        img.save(file, format="JPEG", quality=70)
        img = Image.open(io.BytesIO(file.getvalue()))
    # Offsets of the upright page from its own center, unaffected by rotation.
    return img.convert("RGBA"), left - w/2, top - h/2


def infer(proc, img):
    proc.stdin.write(struct.pack("<II", *img.size))
    proc.stdin.write(img.tobytes())
    proc.stdin.flush()
    return json.loads(proc.stdout.readline())


def measure(target, lead, row):
    samples = np.array(lead["signal"], dtype=float).reshape(-1, 2)
    # Keep local time zero fixed. No fitted lag, gain or gap filling.
    pred = np.interp(np.arange(len(target))/500, samples[:,0], samples[:,1],
                     left=np.nan, right=np.nan)
    valid = np.isfinite(pred)
    row["covered"] = int(valid.sum())
    if valid.sum() >= len(target)*0.9:
        ref, pred = target[valid], pred[valid]
        err = np.sqrt(np.mean((ref-pred)**2))
        a, b = ref-ref.mean(), pred-pred.mean()
        centered = np.sqrt(np.mean((a-b)**2))
        row["rmse_uv"] = round(float(err*1000), 4)
        row["centered_rmse_uv"] = round(float(centered*1000), 4)
        if a.std() > 0 and b.std() > 0:
            row["pearson"] = round(float(np.corrcoef(a,b)[0,1]), 6)
        if np.ptp(ref) > 0:
            row["height_ratio"] = round(float(np.ptp(pred)/np.ptp(ref)), 4)
        if a.std() > 0 and centered > 0:
            row["snr_db"] = round(float(20*np.log10(a.std()/centered)), 4)


def score(sheet, signal, key, case, left, top):
    n, ppm, height, rhythm, _, _ = CASES[case]
    cols = 12 // n
    layout = bool(sheet and sheet["count"] == n and sheet["rhythm"] == rhythm)
    if sheet:
        left, top = left + sheet["page"]["w"]/2, top + sheet["page"]["h"]/2
    pitch = sheet["pitch"] if sheet else 0
    calibrated = layout and abs(pitch / ppm - 1) <= 0.02
    for j, name in enumerate(NAMES):
        c, r = j // n, j % n
        target = signal[c*5000//cols:(c+1)*5000//cols, j]
        row = dict(record=key.split("/")[-1], case=case, lead=name, layout=int(layout),
                   scale_ok=int(calibrated), detected_px_mm=round(pitch, 5),
                   located=0, covered=0, total=len(target), pearson=None, rmse_uv=None,
                   centered_rmse_uv=None, height_ratio=None, snr_db=None)
        if layout:
            lead = sheet["leads"][j]
            l = left + c * 250 * ppm / cols
            rr = left + (c+1) * 250 * ppm / cols
            y = top + (r+0.5)*height*ppm
            row["located"] = int(lead["name"] == name and abs(lead["x"]-l) <= ppm and
                abs(lead["x"]+lead["w"]-rr) <= ppm and abs((lead["top"] + lead["bottom"])/2 - y) <= height*ppm/4)
            if lead.get("signal"):
                measure(target, lead, row)
        yield row


def summary(rows):
    result = {}
    for case in [*CASES, "combined"]:
        group = [r for r in rows if case in (r["case"],"combined")]
        if not group:
            continue
        pages = [group[i:i+12] for i in range(0, len(group), 12)]
        stats = dict(pages=len(pages), leads=len(group),
                     layout=sum(g[0]["layout"] for g in pages),
                     scale_ok=sum(g[0]["scale_ok"] for g in pages),
                     located=sum(r["located"] for r in group),
                     all_located=sum(all(r["located"] for r in g) for g in pages),
                     all_12_r_ge_090=sum(all(r["pearson"] is not None and r["pearson"]>=.9 for r in g) for g in pages),
                     coverage=round(sum(r["covered"] for r in group)/sum(r["total"] for r in group),6),
                     scored=sum(r["pearson"] is not None for r in group),
                     r_ge_090=sum(r["pearson"] is not None and r["pearson"]>=.9 for r in group))
        for metric in ("pearson", "rmse_uv", "centered_rmse_uv", "height_ratio", "snr_db"):
            values = [r[metric] for r in group if r[metric] is not None]
            if values:
                stats[metric+"_p10_p50_p90"] = np.round(np.percentile(values,[10,50,90]),4).tolist()
        result[case] = stats
    return result


def work(job):
    """Evaluate a few recordings in their own Node process."""
    cache, wasm, cases, items = job
    command = ["node", str(Path(__file__).with_name("run.cjs"))] + ([str(wasm)] if wasm else [])
    rows = []
    with subprocess.Popen(command, stdin=subprocess.PIPE, stdout=subprocess.PIPE) as proc:
        for i, key in items:
            signal = load(cache, key)
            for case in cases:
                img, left, top = render(signal, case, 2026+i)
                rows.extend(score(infer(proc, img), signal, key, case, left, top))
        proc.stdin.close()
        assert proc.wait() == 0
    return rows


def main():
    p = argparse.ArgumentParser()
    p.add_argument("--cache", type=Path, default=Path("bench/cache"))
    p.add_argument("--fold", type=int, choices=[9,10], default=9)
    p.add_argument("--out", type=Path, required=True)
    p.add_argument("--cases", nargs="+", choices=list(CASES), default=list(CASES))
    p.add_argument("--wasm", type=Path, help="Engine to test. Default: dist/paperecg.wasm")
    p.add_argument("--jobs", type=int, default=4)
    args = p.parse_args()
    items = list(enumerate(records(args.cache,args.fold)))
    args.out.mkdir(parents=True,exist_ok=True)
    start = time.monotonic()
    chunks = [(args.cache, args.wasm, args.cases, items[i:i+5]) for i in range(0, len(items), 5)]
    with ProcessPoolExecutor(args.jobs) as pool:
        rows = [row for part in pool.map(work, chunks) for row in part]
    print(len(items), "records in", round(time.monotonic()-start, 1), "s", flush=True)
    with (args.out/"leads.csv").open("w",newline="") as f:
        writer=csv.DictWriter(f,fieldnames=list(rows[0]),lineterminator="\n")
        writer.writeheader()
        writer.writerows(rows)
    text=json.dumps(dict(fold=args.fold, results=summary(rows)),indent=2)
    (args.out/"summary.json").write_text(text+"\n")
    print(text)


if __name__ == "__main__":
    main()
