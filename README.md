# PaperECG

**Turn a printed ECG strip into a time–voltage CSV in your browser.** A small Rust engine compiled to WebAssembly traces dark ink, estimates red grid spacing and converts pixels into seconds and millivolts. All image processing runs on your device.

[**Open the live demo**](https://minnnnnnn9.github.io/PaperECG/) · [Offline HTML](https://minnnnnnn9.github.io/PaperECG/PaperECG-offline.html) · [繁體中文](README.zh-TW.md) · [MIT license](LICENSE)

[![The PaperECG workbench comparing a synthetic paper strip with its extracted waveform](docs/workbench.png)](https://minnnnnnn9.github.io/PaperECG/)

## Try it in 30 seconds

1. Open the [demo](https://minnnnnnn9.github.io/PaperECG/). The built-in synthetic Lead II strip goes through the same image processing as your own files.
2. Turn on **Overlay** and drag the divider across a peak. Zoom in to check how the blue trace follows the ink.
3. Switch paper speed between 25 and 50 mm/s. The same pixels now represent half as much time. Reset to 25 mm/s and select **Export CSV**.

To work offline, select **Guide → Download offline app** and open the saved HTML in a modern browser. The file includes the WebAssembly engine, UI and font. The hosted app fetches static assets from GitHub Pages. It has no image upload endpoint, analytics, remote model or third-party runtime CDN.

## Digitize a strip

- **Open** or drop a PNG, JPEG or WebP up to 20 MB. Flat scans with a dark, continuous waveform and light red grid work best. Images are scaled down if they exceed 8 million pixels or 8192 pixels per side.
- **Crop** one horizontal lead, excluding text, neighboring traces and calibration pulses. Rotate in 90° steps if needed. Applying a crop resets calibration.
- **Calibrate** paper speed (25 or 50 mm/s) and gain (5, 10 or 20 mm/mV) from the printout. Confirm that the estimated spacing corresponds to a **1 mm minor square**. Faint minor lines can leave only the 5 mm rulings visible and cause a fivefold scale error. Use the ruler to click the left and right edges of a known 5 mm square or enter pixels/mm for the working image.
- **Check the baseline**. The automatic zero is the median trace height. Use **Set on image** to pick a known isoelectric point. Adjust sensitivity to recover faint lines and verify the overlay again.
- **Export** one sample per column of the cropped working image. Missing voltages stay blank. Coverage is the fraction of columns with detected ink. Even 100% coverage can follow the wrong line. Export requires a valid scale and at least 30% coverage.

**Research prototype.** No clinical validation, diagnosis, automatic 12-lead separation, perspective correction or waveform interpretation. Both axes must have the same physical pixel scale. Shadows, colored ink, dark grids, thick strokes and overlapping leads may distort peaks or produce a plausible but incorrect trace. Always check against the original.

## What the CSV represents

| Column | Calculation |
| --- | --- |
| `time_s` | Zero-based column / (pixels per mm × paper speed in mm/s) |
| `voltage_mV` | (baseline row − trace row) / (pixels per mm × gain in mm/mV) |

The displayed sample rate reflects the raster resolution. The original recorder's sample rate cannot be inferred from these pixels. At 20 px/mm and 25 mm/s, the 2500-column sample has 500 samples/s. Its timestamps span 0 to 4.998 s.

## How it works

- [Rust extraction](src/lib.rs) uses the brightest color channel to reduce grid interference, thresholds against the paper brightness and collects vertical runs of dark pixels. Dynamic programming favors dark, connected runs, then takes their intensity-weighted centers. Missing columns split the path.
- [Grid estimation](src/grid.rs) projects red excess along columns and checks that neighboring line spacings agree. Ambiguous estimates require manual calibration.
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

The [Rust tests](tests/strip.rs) exercise generated strips with known coordinates, spurious marks and gaps. The [browser tests](tests/browser.py) import independent PNG, JPEG and WebP fixtures, check calibration and CSV output, exercise the controls and check for network requests during interaction. These synthetic checks do not establish accuracy on patient recordings.

## Contributing

Reproducible edge cases are welcome. Include browser version, calibration settings and a **synthetic** reproduction. Keep patient images and identifiers out of public issues, pull requests and screenshots.

Code is [MIT licensed](LICENSE). Inter is bundled under the [SIL Open Font License](web/Inter-LICENSE.txt).
