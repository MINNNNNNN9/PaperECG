# PaperECG

**Digitize 12-lead ECG sheets and single strips in your browser.** A small Rust engine compiled to WebAssembly levels tilted pages, traces dark ink, measures the red grid and converts pixels into seconds and millivolts. All image processing runs on your device.

[**Open the live demo**](https://minnnnnnn9.github.io/PaperECG/) · [Offline HTML](https://minnnnnnn9.github.io/PaperECG/PaperECG-offline.html) · [繁體中文](README.zh-TW.md) · [PTB-XL results](bench/README.md) · [Changelog](CHANGELOG.md) · [MIT license](LICENSE)

[![The PaperECG workbench comparing a synthetic 12-lead sheet with its extracted waveform](docs/workbench.png)](https://minnnnnnn9.github.io/PaperECG/)

## Try it in 30 seconds

1. Open the [demo](https://minnnnnnn9.github.io/PaperECG/). The default synthetic sheet goes through the same pixel-based detection as a local image. Click a trace or one of the 12 lead buttons to inspect it.
2. Turn on **Overlay** and drag the divider across a peak. Zoom in to check how the blue trace follows the ink.
3. Switch paper speed between 25 and 50 mm/s. The same pixels now represent half as much time. Reset to 25 mm/s, check the lead order and select **Export 12 leads · CSV**.

To work offline, select **Guide → Download offline app** and open the saved HTML in a modern browser. The file includes the WebAssembly engine, UI and font. The hosted app fetches static assets from GitHub Pages. It has no image upload endpoint, analytics, remote model or third-party runtime CDN.

## Working with a 12-lead sheet

Auto-detect looks for evenly spaced rows, estimates the horizontal signal extent and divides it into equal-width columns. It supports **3 × 4, 6 × 2 and 12 × 1** sheets with a rhythm strip at the bottom, and 3 × 4 with up to three. Bottom rhythm strips are preserved as `R1`–`R3` for inspection and CSV export.

Six rows can be 6 × 2 or 3 × 4 above three rhythm strips. PaperECG tells them apart by the fixed relations between limb leads (I − II + III = 0 and aVR + aVL + aVF = 0). The same check catches a page whose top row was cropped, where every name would be wrong. If no arrangement fits clearly, it asks you to choose.

| Layout | Conventional order |
| --- | --- |
| 3 × 4 | I, aVR, V1, V4 / II, aVL, V2, V5 / III, aVF, V3, V6 |
| 6 × 2 | I, II, III, aVR, aVL, aVF on the left and V1–V6 on the right |
| 12 × 1 | I, II, III, aVR, aVL, aVF, V1–V6 from top to bottom |

**Names are inferred from position.** Compare them with the original using **Check order**. Choosing another name swaps the two labels. No text recognition or polarity correction is performed. If detection fails, crop tightly to the 12 primary cells and choose the layout manually. Manual mode uses equal-height rows across the entire crop.

Use **Isolate** to inspect the selected lead, or turn on the overlay to review all 12. The chart and stats refer to the selected lead. Paper speed, gain and grid scale apply to the sheet. Baselines are independent. The small download button saves one lead. The main button exports a long-form CSV with `lead,time_s,voltage_mV`. Every lead starts at **its own zero**. Different printed columns may represent different time windows. The file makes no simultaneity assumption.

## PTB-XL reconstruction benchmark

We rendered 100 held-out [PhysioNet PTB-XL](https://doi.org/10.13026/kfzx-aw45) recordings from 100 patients in eight conditions each, including tilted pages and three rhythm strips. On these 800 **simulated paper pages**, v0.4.0 located all 12 lead cells on 794 pages and refused the other 6. Across 9,519 scored segments, median Pearson r was **0.9844** and median voltage RMSE was **47.5 µV**. Counting failed pages, 9,416 of 9,600 segments reached r ≥ 0.90. All 12 segments met that threshold on 709 of 800 pages. In the four conditions that v0.2.0 was tested on, 4,712 instead of 4,424 of 4,800 segments reached it.

Closely spaced 12 × 1 sheets were the most difficult. Inspect V2–V5 carefully for contamination from adjacent rows. These results measure waveform recovery on generated images. Real-world scan performance and clinical accuracy remain untested. [Methods, failures and per-lead results](bench/README.md).

## Image and calibration tips

- **Open** or drop a PNG, JPEG or WebP up to 20 MB. A tilt of up to about 5° is corrected from the printed grid, in color or black and white. The removed angle is shown above the image. Pages without a visible grid are not turned. Flat scans with a dark, continuous waveform and light red grid work best. Images are scaled down if they exceed 8 million pixels or 8192 pixels per side.
- **Crop** out headers and calibration pulses as needed, or switch to **4-corner flatten** to rectify perspective-distorted phone photos. For a single strip, exclude neighboring traces and text. Rotate in 90° steps if needed. Applying a crop resets calibration.
- **Calibrate** paper speed (25 or 50 mm/s) and gain (5, 10 or 20 mm/mV) from the printout. Confirm that the estimated spacing corresponds to a **1 mm minor square**. Auto-detection supports red, green, blue and grayscale grids, cross-checks horizontal and vertical spacing, and stays blank if 1 mm and 5 mm lines cannot be told apart or the two axes disagree. Use the ruler to click the left and right edges of a known 5 mm square or enter pixels/mm for the working image.
- **Check the baseline**. The automatic zero is the median trace height. Use **Set on image** to pick a known isoelectric point. Adjust sensitivity to recover faint lines and verify the overlay again.
- **Export** one sample per column of the cropped working image by default, or resample linearly to **250 Hz** or **500 Hz**. Missing voltages stay blank without interpolation across gaps. Coverage is the fraction of columns with detected ink. Even 100% coverage can follow the wrong line. Export requires a valid scale and at least 30% coverage. You can also use keyboard shortcuts (`←`/`→` to switch leads, `Space` for overlay, `+`/`-`/`0` to zoom).

**Research prototype.** No clinical validation, diagnosis, perspective correction or waveform interpretation. Both axes must have the same physical pixel scale. Shadows, colored ink, dark grids, blur and overlapping leads may distort peaks or produce a plausible but incorrect trace. Always check against the original.

## What the CSV represents

| Column | Calculation |
| --- | --- |
| `time_s` | Zero-based column / (pixels per mm × paper speed in mm/s) |
| `voltage_mV` | (baseline row − trace row) / (pixels per mm × gain in mm/mV) |

The displayed sample rate reflects the raster resolution. The original recorder's sample rate cannot be inferred from these pixels. At 20 px/mm and 25 mm/s, the 2500-column single-strip sample has 500 samples/s. Its timestamps span 0 to 4.998 s.

## How it works

- [Leveling](src/level.rs) finds the angle at which the grid lines of both directions add up to the sharpest profile, then rotates the page. Rulings must stand out across the whole page, so traces and text alone do not turn it.
- [Sheet segmentation](src/sheet.rs) filters small connected components, counts columns with ink in sliding vertical bands and locates regularly spaced rows. All rows are then followed together. Outside its own row, a path avoids ink that belongs to another, so a tall peak can cross a neighboring line and return.
- [Rust extraction](src/lib.rs) uses the brightest color channel to reduce grid interference, thresholds against the paper brightness and collects vertical runs of dark pixels. Dynamic programming favors dark, connected runs. The [pen position](src/stroke.rs) is the intensity-weighted center of a run. At a sharp tip, where the run also contains both flanks, it is measured from the outer edge. Missing columns split the path.
- [Grid estimation](src/grid.rs) projects red excess along columns and checks that neighboring line spacings agree. It then looks for fainter lines at the fifths, a heavier fifth line, or a plausible width for a 12-lead sheet. Ambiguous estimates require manual calibration.
- [Wasm bridge](src/wasm.rs) exposes owned buffers for RGBA input and numeric output. The [browser UI](web/) handles local image decoding, crop selection, canvas rendering and CSV download. There are no third-party Rust dependencies.

## Build and test

Use stable Rust 1.88+ with rustup and Python 3.9+. No Node.js build step is required.

```sh
git clone https://github.com/MINNNNNNN9/PaperECG.git
cd PaperECG
rustup target add wasm32-unknown-unknown
cargo test --locked
python3 scripts/build.py
python3 -m http.server 4321 --bind 127.0.0.1 --directory dist
```

Open [localhost:4321](http://127.0.0.1:4321/). The build also creates `dist/PaperECG-offline.html`. The public site serves a copy of `dist/` from the root of the `gh-pages` branch. Edit sources on `main` and rebuild before updating that branch.

Optional browser tests use Python Playwright and Chromium. Run in another terminal with the local server running.

```sh
python3 -m venv .venv
. .venv/bin/activate
python -m pip install playwright
python -m playwright install chromium
python tests/browser.py
```

The [Rust tests](tests/) exercise generated strips and sheets with known coordinates, tilt, faint grids, crossing rows, spurious marks and gaps. The [browser tests](tests/browser.py) import independent PNG, JPEG and WebP fixtures, turn a page by known angles, check calibration and CSV output, exercise the controls and check for network requests during interaction. These synthetic checks do not establish accuracy on patient recordings.

## Contributing

Reproducible edge cases are welcome. Include browser version, calibration settings and a **synthetic** reproduction. Keep patient images and identifiers out of public issues, pull requests and screenshots.

Code is [MIT licensed](LICENSE). Inter is bundled under the [SIL Open Font License](web/Inter-LICENSE.txt).
