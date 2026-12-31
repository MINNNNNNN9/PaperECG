"""Separate diagnostic using two already rendered ECG-Image-Kit examples."""
import argparse
import csv
import hashlib
from pathlib import Path
import subprocess
from urllib.request import urlopen

import numpy as np
from PIL import Image
from data import NAMES, load
from evaluate import infer, measure


BASE = ("https://raw.githubusercontent.com/alphanumericslab/ecg-image-kit/"
        "a52b8c0bd2f0bf347f9ec4a84b5edb07c08963dd/"
        "codes/ecg-image-generator/SampleData/PTB_XL_op/")
CHECKS = {
    "00005_hr": "395169b4e1504f2798738489ce8bbadd2e3c3e7fcc192bf34ac0fee7680898ca",
    "00011_hr": "aea996fe3622b0d2458052ca61a378ce5f719c0caab597f56d1d747e31aa7fa4",
}


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--cache", type=Path, default=Path("bench/cache"))
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--wasm", type=Path, help="Engine to test. Default: dist/paperecg.wasm")
    args = parser.parse_args()
    engine = [str(args.wasm)] if args.wasm else []
    args.out.mkdir(exist_ok=True, parents=True)
    rows = []
    with subprocess.Popen(["node", str(Path(__file__).with_name("run.cjs")), *engine],
                          stdin=subprocess.PIPE, stdout=subprocess.PIPE) as proc:
        for key, digest in CHECKS.items():
            signal = load(args.cache, "records500/00000/" + key)
            image = args.cache / (key + "-0.png")
            if not image.exists():
                with urlopen(BASE + image.name, timeout=40) as response:
                    image.write_bytes(response.read())
            assert hashlib.sha256(image.read_bytes()).hexdigest() == digest
            sheet = infer(proc, Image.open(image).convert("RGBA"))
            assert sheet and (sheet["count"], sheet["rhythm"]) == (3, 1)
            for i, name in enumerate(NAMES):
                start = i // 3 * 1250
                row = dict(record=key, lead=name, total=1250)
                measure(signal[start:start+1250, i], sheet["leads"][i], row)
                rows.append(row)
        proc.stdin.close()
        assert proc.wait() == 0
    with (args.out/"kit.csv").open("w", newline="") as f:
        writer = csv.DictWriter(f, fieldnames=list(rows[0]), lineterminator="\n")
        writer.writeheader()
        writer.writerows(rows)
    for key in ("pearson", "rmse_uv", "centered_rmse_uv", "height_ratio"):
        print(key, "median", np.median([r[key] for r in rows]))


if __name__ == "__main__":
    main()
