"""Download the documented PTB-XL subset. Never publish the cache."""
import csv
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import hashlib
import random
import re
import time
import urllib.request

import numpy as np

BASE = "https://physionet.org/files/ptb-xl/1.0.3/"
METADATA = "7600de9c1b27d181d850b3c6038a35d7c3ddb6bb33b702e3a20252a6859d216b"
NAMES = "I II III aVR aVL aVF V1 V2 V3 V4 V5 V6".split()


def fetch(root, name):
    local = root / name
    if not local.exists():
        local.parent.mkdir(parents=True, exist_ok=True)
        for i in range(4):
            try:
                with urllib.request.urlopen(BASE + name, timeout=40) as response:
                    payload = response.read()
                if name.endswith(".dat") and len(payload) != 120000:
                    raise ValueError("Invalid record length")
                local.write_bytes(payload)
                break
            except OSError:
                if i == 3:
                    raise
                time.sleep(2 ** i)
    return local.read_bytes()


def records(root, fold):
    metadata = fetch(root, "ptbxl_database.csv")
    assert hashlib.sha256(metadata).hexdigest() == METADATA, "Unexpected metadata revision"
    rows = csv.DictReader(metadata.decode("utf-8").splitlines())
    distinct = {r["patient_id"]: r["filename_hr"] for r in rows if int(r["strat_fold"]) == fold}
    selection = random.Random(2026).sample(list(distinct.values()), {9: 40, 10: 100}[fold])
    assert all(re.fullmatch(r"records500/\d{5}/\d{5}_hr", f) for f in selection)
    return selection


def load(root, key):
    header = fetch(root, key + ".hea").decode("ascii").splitlines()
    assert header[0].split() == [key.split("/")[-1], "12", "500", "5000"]
    raw = fetch(root, key + ".dat")
    signal = np.frombuffer(raw, dtype="<i2").reshape(5000, 12)
    for i, name in enumerate(NAMES):
        row = header[i+1].split()
        assert row[-1].upper() == name.upper() and row[1] == "16"
        assert row[2] in ("1000.0(0)/mV", "1000(0)/mV")
        assert int(row[5]) == signal[0, i]
        assert int(row[6]) % 65536 == signal[:, i].sum() % 65536
    assert not np.any(signal == -32768)
    return signal.astype(float) / 1000.0


if __name__ == "__main__":
    import sys
    root = Path(sys.argv[1])
    with ThreadPoolExecutor(3) as pool:
        for fold in (9, 10):
            keys = records(root, fold)
            for result in pool.map(lambda key: load(root, key), keys):
                pass
            print(f"Verified {len(keys)} records from fold {fold}")
