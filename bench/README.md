# PaperECG v0.4.0 benchmark

[PhysioNet PTB-XL v1.0.3](https://physionet.org/content/ptb-xl/1.0.3/) provides clinical digital waveforms. We rendered each recording into eight simulated ECG pages and ran the release WebAssembly binary on the pixels. The reference waveforms were never passed to the digitizer. The study measures reconstruction under controlled conditions. It does not estimate performance on real scans, phone photos or diagnoses.

[Per-lead CSV](results/leads.csv) · [Summary JSON](results/summary.json) · [Separate ECG-Image-Kit check](results/kit.csv) · [Live demo](https://minnnnnnn9.github.io/PaperECG/)

## Results

The test set includes 100 recordings from 100 patients. Each record appears in eight conditions, so the 800 pages are correlated. Lead-level aggregates include 9,600 segments, with 9,519 scored. Failures count against all success fractions. Medians use scored segments.

| Paper format | All cells located | Segments with r ≥ 0.90 | Pages with all 12 at r ≥ 0.90 | Median r | Median RMSE (µV) | 90th percentile RMSE (µV) | Median height ratio |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 × 4 | 100/100 | 1,197/1,200 | 97/100 | 0.9894 | 47.2 | 117.3 | 0.990 |
| 6 × 2 | 100/100 | 1,198/1,200 | 98/100 | 0.9863 | 43.0 | 102.8 | 0.979 |
| 12 × 1 | 97/100 | 1,150/1,200 | 86/100 | 0.9857 | 40.8 | 91.7 | 0.979 |
| 3 × 4 with rhythm row, JPEG | 100/100 | 1,167/1,200 | 76/100 | 0.9731 | 55.9 | 133.7 | 0.963 |
| 3 × 4 with three rhythm rows | 100/100 | 1,191/1,200 | 93/100 | 0.9861 | 50.5 | 124.9 | 0.977 |
| 3 × 4, tilted | 100/100 | 1,194/1,200 | 95/100 | 0.9854 | 50.3 | 120.2 | 0.986 |
| 6 × 2, tilted | 100/100 | 1,189/1,200 | 91/100 | 0.9812 | 47.7 | 107.8 | 0.974 |
| 12 × 1, tilted | 97/100 | 1,130/1,200 | 73/100 | 0.9797 | 45.7 | 103.0 | 0.972 |
| **Combined** | **794/800** | **9,416/9,600** | **709/800** | **0.9844** | **47.5** | **112.3** | **0.979** |

**What failed?** Three recordings failed automatic segmentation in both 12 × 1 conditions (`01994_hr`, `06098_hr`, `08482_hr`). PaperECG refused these six pages and disabled export. On located pages, 9 segments had too many gaps to be scored and 103 were below the correlation threshold. Dense 12 × 1 pages remain the hardest, because large deflections enter adjacent rows. V4 was the weakest lead with 768/800 segments at r ≥ 0.90. A correct grid or high pixel coverage alone cannot certify the result. Inspect the leads before using the data.

## Comparison with v0.2.0

The same 800 pages were given to the v0.2.0 binary. It reproduces its published results for the first four conditions exactly. The height ratio divides the peak-to-peak height of a recovered segment by that of the source. Values below 1 mean flattened peaks.

| Paper format | r ≥ 0.90, v0.2.0 | r ≥ 0.90, v0.4.0 | Height ratio, v0.2.0 | Height ratio, v0.4.0 |
| --- | ---: | ---: | ---: | ---: |
| 3 × 4 | 1,194/1,200 | 1,197/1,200 | 0.936 | 0.990 |
| 6 × 2 | 1,120/1,200 | 1,198/1,200 | 0.906 | 0.979 |
| 12 × 1 | 949/1,200 | 1,150/1,200 | 0.912 | 0.979 |
| 3 × 4 with rhythm row, JPEG | 1,161/1,200 | 1,167/1,200 | 0.879 | 0.963 |
| 3 × 4 with three rhythm rows | 0/1,200 | 1,191/1,200 | — | 0.977 |
| 3 × 4, tilted | 27/1,200 | 1,194/1,200 | 0.945 | 0.986 |
| 6 × 2, tilted | 38/1,200 | 1,189/1,200 | 0.958 | 0.974 |
| 12 × 1, tilted | 21/1,200 | 1,130/1,200 | 0.917 | 0.972 |

v0.2.0 took all pages with three rhythm rows for 6 × 2 and assigned wrong lead names. Of the 300 tilted pages, it found no scale or layout on 248. On 37 it read the 5 mm rulings as 1 mm lines, so time and voltage were five times too small. It gave no warning in these cases or for the rhythm rows.

## Protocol

- **Selection.** Follow the [PTB-XL fold recommendation](https://physionet.org/content/ptb-xl/1.0.3/#description). Use 40 records from fold 9 during development. Freeze the extraction logic before evaluating 100 records from fold 10. The fold 10 scores of v0.2.0 and v0.3.0 were already public and known; those of v0.4.0 were computed once, after the freeze. Keep the last file in metadata order per patient in each fold and use Python's `random.Random(2026).sample`. Validate the metadata hash, channel order, gain, length, initial values and per-channel WFDB checksums. No model training or diagnosis labels are involved.
- **Rendering.** Each recording has 12 channels sampled at 500 Hz for 10 seconds. The independent [Pillow renderer](evaluate.py) draws label text, a red grid, variable margins and dark traces at 25 mm/s and 10 mm/mV. Three rows use 10 pixels/mm and 36 mm spacing, six use 8 and 28, and twelve use 8 and 21. The fourth condition has three primary rows, an extra full lead II strip, 7 pixels/mm, 32 mm spacing and JPEG quality 70. The fifth has three primary rows above full strips of leads II, V1 and V5. The last three repeat the first three layouts, turned by a random angle of up to 3° in either direction. Each printed column advances in time. A lead shows 2.5, 5 or 10 seconds according to the number of columns. All pages use the conventional lead order.
- **Inference.** [Node](run.cjs) calls the browser's [shared Wasm bridge](../web/engine.js) with the decoded pixels, automatic leveling, auto layout, sensitivity 50, automatically estimated red grid, median baseline and the printed speed and gain. The true locations, format and pixel pitch are only available for scoring. No manual corrections. The browser's file decoding, 8 MP limit and interface are tested separately.
- **Localization.** Require the correct row count and rhythm-row status, the standard lead at that position, left and right edges within 1 mm of the intended interval, and a nominal band center within one quarter of the row height. The sheet passes when all 12 pass. The scale check allows 2% relative error. Names follow a fixed order. This benchmark does not evaluate OCR, nonstandard lead order or false detections on arbitrary images.
- **Reconstruction.** Interpolate the recovered time series onto the source 500 Hz grid within each displayed time window. Preserve missing voltages and exclude samples beyond the recovered time range. No fitted time shift, gain or offset. Require 90% of target samples to compute errors. Pearson r requires nonzero variance. Coverage over all target samples, including failures, was 98.39%.
- **Metrics.** Pearson r compares shape and is insensitive to constant offsets and positive rescaling. The 0.90 cutoff is a descriptive engineering threshold without clinical significance. RMSE is the square root of mean squared voltage error against the original samples in microvolts, including baseline error. The height ratio compares peak-to-peak heights. Additional columns give RMSE after subtracting each signal's own mean and centered SNR in dB, computed as 20 log10(reference standard deviation / centered RMSE) in matching units. These are project metrics, not official Challenge scores.

## Independent renderer check

[ECG-Image-Kit](https://github.com/alphanumericslab/ecg-image-kit/tree/a52b8c0bd2f0bf347f9ec4a84b5edb07c08963dd/codes/ecg-image-generator/SampleData/PTB_XL_op) provides two rendered PTB-XL examples. The app recognized the three primary rows and trailing rhythm strip in both. Against the corresponding original PTB-XL signals, median r was 0.9787, median raw RMSE was 84.2 µV and the median height ratio was 0.971 across 24 segments (v0.2.0: 0.9746, 87.4 µV and 0.889). RMSE after subtracting the mean was 37.8 µV, slightly worse than 34.0 µV in v0.2.0. These images were used during development to check compatibility, including border handling. They are separate from held-out results. Both are computer-generated images.

## Reproduce

Use the repository root. The reference run used Rust 1.101.0, Node 23.9.0 and Python 3.12 on macOS (Apple silicon). Install the [pinned Python packages](requirements.txt). Network access is required on the first run for public data. Keep the cache local.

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

The last evaluation takes about a minute. To compare another build, pass its binary with `--wasm`. Use `--cases` to run some conditions only.

The tested Wasm SHA-256 was `2e45117d059d727e49bbe447709826bdb75baa1feb14609a2534d1c3fcfc55d0`. Toolchain changes, image codecs and font rendering can affect the binary or numeric results. The repository includes derived scores and public record names only. No raw waveform, clinical metadata or patient images are bundled.

## Sources and attribution

- Wagner P, Strodthoff N, Bousseljot R, Samek W, Schaeffter T. [PTB-XL, a large publicly available electrocardiography dataset, version 1.0.3](https://doi.org/10.13026/kfzx-aw45). PhysioNet, 2022, [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). The measurements above are derived from newly rendered images and digitized estimates.
- Wagner P et al. [PTB-XL, a large publicly available electrocardiography dataset](https://doi.org/10.1038/s41597-020-0495-6). Scientific Data 7, 154 (2020).
- Goldberger AL et al. [PhysioBank, PhysioToolkit, and PhysioNet](https://doi.org/10.1161/01.CIR.101.23.e215). Circulation 101, e215–e220 (2000).
- [PhysioNet Challenge 2024](https://moody-challenge.physionet.org/2024/) describes the use of synthetic paper renderings for ECG digitization.
