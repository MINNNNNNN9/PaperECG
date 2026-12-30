# PaperECG v0.2.0 benchmark

[PhysioNet PTB-XL v1.0.3](https://physionet.org/content/ptb-xl/1.0.3/) provides clinical digital waveforms. We rendered each recording into four simulated ECG pages and ran the release WebAssembly binary on the pixels. The reference waveforms were never passed to the digitizer. The study measures reconstruction under controlled conditions. It does not estimate performance on real scans, phone photos or diagnoses.

[Per-lead CSV](results/leads.csv) · [Summary JSON](results/summary.json) · [Separate ECG-Image-Kit check](results/kit.csv) · [Live demo](https://minnnnnnn9.github.io/PaperECG/)

## Results

The test set includes 100 recordings from 100 patients. Each record appears in four layouts, so the 400 pages are correlated. Lead-level aggregates include 4,800 segments, with 4,764 scored. Failures count against all success fractions. Medians use scored segments.

| Paper format | All cells located | Segments with r ≥ 0.90 | Pages with all 12 at r ≥ 0.90 | Median r | Median RMSE (µV) | 90th percentile RMSE (µV) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 × 4 | 100/100 | 1,194/1,200 | 96/100 | 0.9879 | 48.4 | 122.4 |
| 6 × 2 | 100/100 | 1,120/1,200 | 59/100 | 0.9820 | 46.5 | 128.2 |
| 12 × 1 | 97/100 | 949/1,200 | 14/100 | 0.9787 | 44.8 | 204.4 |
| 3 × 4 with rhythm row, JPEG | 100/100 | 1,161/1,200 | 73/100 | 0.9703 | 57.9 | 140.0 |
| **Combined** | **397/400** | **4,424/4,800** | **242/400** | **0.9815** | **49.7** | **142.3** |

**What failed?** Three 12 × 1 pages failed automatic segmentation (`01994_hr`, `06098_hr`, `08482_hr`). Another 340 segments were scored below the correlation threshold. Large deflections that enter an adjacent row can be assigned to the wrong trace. V4 and V5 were particularly sensitive. Across all layouts 307/400 V4 segments and 314/400 V5 segments reached r ≥ 0.90. A correct grid or high pixel coverage alone cannot certify the result. Inspect these leads before using the data.

## Protocol

- **Selection.** Follow the [PTB-XL fold recommendation](https://physionet.org/content/ptb-xl/1.0.3/#description). Use 8 records from fold 9 during development. Freeze the extraction logic before evaluating 100 records from fold 10. Keep the last file in metadata order per patient in each fold and use Python's `random.Random(2026).sample`. Validate the metadata hash, channel order, gain, length, initial values and per-channel WFDB checksums. No model training or diagnosis labels are involved.
- **Rendering.** Each recording has 12 channels sampled at 500 Hz for 10 seconds. The independent [Pillow renderer](evaluate.py) draws label text, a red grid, variable margins and dark traces at 25 mm/s and 10 mm/mV. Three rows use 10 pixels/mm and 36 mm spacing, six use 8 and 28, and twelve use 8 and 21. The fourth condition has three primary rows, an extra full lead II strip, 7 pixels/mm, 32 mm spacing and JPEG quality 70. Each printed column advances in time. A lead shows 2.5, 5 or 10 seconds according to the number of columns. All pages are upright and use the conventional lead order.
- **Inference.** [Node](run.cjs) calls the browser's [shared Wasm bridge](../web/engine.js) with the decoded pixels, auto layout, sensitivity 50, automatically estimated red grid, median baseline and the printed speed and gain. The true locations, format and pixel pitch are only available for scoring. No manual corrections. The browser's file decoding, 8 MP limit and interface are tested separately.
- **Localization.** Require the correct row count and rhythm-row status, the standard lead at that position, left and right edges within 1 mm of the intended interval, and a nominal band center within one quarter of the row height. The sheet passes when all 12 pass. The scale check allows 2% relative error. Names follow a fixed order. This benchmark does not evaluate OCR, nonstandard lead order or false detections on arbitrary images.
- **Reconstruction.** Interpolate the recovered time series onto the source 500 Hz grid within each displayed time window. Preserve missing voltages and exclude samples beyond the recovered time range. No fitted time shift, gain or offset. Require 90% of target samples to compute errors. Pearson r requires nonzero variance. Coverage over all target samples, including failures, was 98.31%.
- **Metrics.** Pearson r compares shape and is insensitive to constant offsets and positive rescaling. The 0.90 cutoff is a descriptive engineering threshold without clinical significance. RMSE is the square root of mean squared voltage error against the original samples in microvolts, including baseline error. Additional columns give RMSE after subtracting each signal's own mean and centered SNR in dB, computed as 20 log10(reference standard deviation / centered RMSE) in matching units. These are project metrics, not official Challenge scores.

## Independent renderer check

[ECG-Image-Kit](https://github.com/alphanumericslab/ecg-image-kit/tree/a52b8c0bd2f0bf347f9ec4a84b5edb07c08963dd/codes/ecg-image-generator/SampleData/PTB_XL_op) provides two rendered PTB-XL examples. The app recognized the three primary rows and trailing rhythm strip in both. Against the corresponding original PTB-XL signals, median r was 0.9746 and median raw RMSE was 87.4 µV across 24 segments. These images were used during development to check compatibility, including border handling. They are separate from held-out results. Both are computer-generated images.

## Reproduce

Use the repository root. The reference run used Rust 1.101.0, Node 24.22.3 and Python 3.12.14 on Linux. Install the [pinned Python packages](requirements.txt). Network access is required on the first run for public data. Keep the cache local.

```sh
rustup target add wasm32-unknown-unknown
python3 scripts/build.py
python3 -m venv .venv
. .venv/bin/activate
python -m pip install -r bench/requirements.txt
python bench/evaluate.py --fold 9 --out bench/cache/dev
python bench/evaluate.py --fold 10 --out bench/cache/test
python bench/check_kit.py --out bench/cache/kit
diff -u bench/results/summary.json bench/cache/test/summary.json
```

The tested Wasm SHA-256 was `2dbc9ea45dc4520e6b19b8e6afaa21d616c65f93e9f9c80419f816fa1a5adbd5`. Toolchain changes, image codecs and font rendering can affect the binary or numeric results. The repository includes derived scores and public record names only. No raw waveform, clinical metadata or patient images are bundled.

## Sources and attribution

- Wagner P, Strodthoff N, Bousseljot R, Samek W, Schaeffter T. [PTB-XL, a large publicly available electrocardiography dataset, version 1.0.3](https://doi.org/10.13026/kfzx-aw45). PhysioNet, 2022, [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). The measurements above are derived from newly rendered images and digitized estimates.
- Wagner P et al. [PTB-XL, a large publicly available electrocardiography dataset](https://doi.org/10.1038/s41597-020-0495-6). Scientific Data 7, 154 (2020).
- Goldberger AL et al. [PhysioBank, PhysioToolkit, and PhysioNet](https://doi.org/10.1161/01.CIR.101.23.e215). Circulation 101, e215–e220 (2000).
- [PhysioNet Challenge 2024](https://moody-challenge.physionet.org/2024/) describes the use of synthetic paper renderings for ECG digitization.
