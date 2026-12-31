//! Deterministic digitization of an isolated, horizontal rhythm strip.
//! Pixel coordinates refer to the image supplied to `extract`.
mod grid;
mod level;
mod sheet;
mod stroke;
pub use level::{straighten, warp_perspective, Page};
pub use sheet::{count_rows, split_sheet, Lead, Sheet};
use stroke::Run;
#[cfg(target_arch = "wasm32")]
mod wasm;

pub const MAX_PIXELS: usize = 8_000_000;
pub const MAX_SIDE: usize = 8192;

#[derive(Debug)]
pub struct Trace {
    /// Vertical position in each column. NaN means no observed ink.
    pub rows: Vec<f32>,
    pub baseline: f32,
    /// Estimated minor red grid pitch, or None for ambiguous spacing.
    pub pitch: Option<f32>,
    pub coverage: f32,
}

#[derive(Debug, Clone, Copy)]
pub struct Calibration {
    pub pixels_per_mm: f32,
    pub mm_per_second: f32,
    pub mm_per_mv: f32,
    pub baseline_y: f32,
}

impl Calibration {
    /// Interleaved (seconds, millivolts), including missing samples.
    pub fn samples(&self, rows: &[f32]) -> Option<Vec<f32>> {
        let p = self.pixels_per_mm;
        if ![p, self.mm_per_second, self.mm_per_mv]
            .iter()
            .all(|x| x.is_finite() && *x > 0.)
            || !self.baseline_y.is_finite()
        {
            return None;
        }
        let mut out = Vec::with_capacity(rows.len() * 2);
        for (x, y) in rows.iter().enumerate() {
            out.push(x as f32 / (p * self.mm_per_second));
            out.push((self.baseline_y - y) / (p * self.mm_per_mv));
        }
        Some(out)
    }
}

pub fn valid_dimensions(w: usize, h: usize) -> bool {
    (32..=MAX_SIDE).contains(&w) && (12..=MAX_SIDE).contains(&h) && w * h <= MAX_PIXELS
}

// Cheapest left-to-right path. Cost is measured in pixels. Links use the blank
// distance between runs, not just their centers: a steep QRS may span many
// pixels within a single column.
fn follow(cols: &[Vec<Run>]) -> Vec<Run> {
    let mut back: Vec<Vec<usize>> = vec![];
    let mut cost: Vec<f32> = cols[0].iter().map(|r| r.faint).collect();
    for pair in cols.windows(2) {
        let (links, costs): (Vec<_>, Vec<_>) = pair[1]
            .iter()
            .map(|r| {
                let (from, best) = pair[0]
                    .iter()
                    .zip(&cost)
                    .map(|(q, c)| c + r.gap(q).min(32.) * 2. + (q.center - r.center).abs() * 0.04)
                    .enumerate()
                    .min_by(|a, b| a.1.total_cmp(&b.1))
                    .unwrap();
                (from, best + r.faint)
            })
            .unzip();
        back.push(links);
        cost = costs;
    }
    let mut j = (0..cost.len())
        .min_by(|&a, &b| cost[a].total_cmp(&cost[b]))
        .unwrap();
    let mut path = vec![cols[cols.len() - 1][j]];
    for (links, col) in back.iter().zip(cols).rev() {
        j = links[j];
        path.push(col[j]);
    }
    path.reverse();
    path
}

// Brightest channel per pixel, normalized against a coarse local paper-level
// grid when illumination varies across the page (shadows or vignetting).
// Uniform pages take the fast path and keep raw values unchanged.
pub(crate) fn normalized_brightness(rgba: &[u8], w: usize, h: usize) -> Vec<u8> {
    let mut hist = [0usize; 256];
    let mut raw: Vec<u8> = rgba
        .as_chunks::<4>()
        .0
        .iter()
        .map(|p| {
            let v = p[0].max(p[1]).max(p[2]);
            hist[v as usize] += 1;
            v
        })
        .collect();
    let mut count = 0;
    let global_paper = hist
        .iter()
        .position(|&n| {
            count += n;
            count >= raw.len() * 9 / 10
        })
        .unwrap_or(255) as u8;
    const TILE: usize = 64;
    let cols = w.div_ceil(TILE);
    let rows = h.div_ceil(TILE);
    if cols < 2 && rows < 2 {
        return raw;
    }
    let mut tiles = vec![global_paper; cols * rows];
    let (mut lo, mut hi) = (255u8, 0u8);
    let mut tile_hist = [0usize; 256];
    for ty in 0..rows {
        let y0 = ty * TILE;
        let y1 = (y0 + TILE).min(h);
        for tx in 0..cols {
            let x0 = tx * TILE;
            let x1 = (x0 + TILE).min(w);
            tile_hist.fill(0);
            let mut total = 0;
            for y in y0..y1 {
                for &v in &raw[y * w + x0..y * w + x1] {
                    tile_hist[v as usize] += 1;
                    total += 1;
                }
            }
            let target = total * 9 / 10;
            let mut seen = 0;
            let local = tile_hist
                .iter()
                .position(|&n| {
                    seen += n;
                    seen >= target
                })
                .unwrap_or(255) as u8;
            // Ignore dark scanner borders so they are not stretched to white.
            let paper = if local < 80 {
                global_paper
            } else {
                local.max(96)
            };
            tiles[ty * cols + tx] = paper;
            lo = lo.min(paper);
            hi = hi.max(paper);
        }
    }
    if hi.saturating_sub(lo) <= 6 {
        return raw;
    }
    for y in 0..h {
        let fy = (y as f32 + 0.5) / TILE as f32 - 0.5;
        let ty0 = fy.floor().clamp(0., (rows - 1) as f32) as usize;
        let ty1 = (ty0 + 1).min(rows - 1);
        let wy = (fy - ty0 as f32).clamp(0., 1.);
        let row = &mut raw[y * w..(y + 1) * w];
        for (x, v) in row.iter_mut().enumerate() {
            let fx = (x as f32 + 0.5) / TILE as f32 - 0.5;
            let tx0 = fx.floor().clamp(0., (cols - 1) as f32) as usize;
            let tx1 = (tx0 + 1).min(cols - 1);
            let wx = (fx - tx0 as f32).clamp(0., 1.);
            let top = f32::from(tiles[ty0 * cols + tx0]) * (1. - wx)
                + f32::from(tiles[ty0 * cols + tx1]) * wx;
            let bottom = f32::from(tiles[ty1 * cols + tx0]) * (1. - wx)
                + f32::from(tiles[ty1 * cols + tx1]) * wx;
            let local = (top * (1. - wy) + bottom * wy).max(96.);
            *v = ((f32::from(*v) * 255. / local).round()).clamp(0., 255.) as u8;
        }
    }
    raw
}

// Brightest channel, which suppresses red (or blue) paper rulings, and the
// level below which it counts as ink.
fn brightness(rgba: &[u8], w: usize, h: usize, sensitivity: u8) -> (Vec<u8>, u8) {
    let values = normalized_brightness(rgba, w, h);
    let mut hist = [0usize; 256];
    for &v in &values {
        hist[v as usize] += 1;
    }
    let mut count = 0;
    let paper = hist
        .iter()
        .position(|&n| {
            count += n;
            count >= values.len() * 9 / 10
        })
        .unwrap_or(255);
    let drop = 165 - 135 * sensitivity.min(100) as usize / 100;
    (values, paper.saturating_sub(drop) as u8)
}

/// Median of the observed rows and the share of columns that have one.
fn level(rows: &[f32]) -> Option<(f32, f32)> {
    let mut seen: Vec<_> = rows.iter().copied().filter(|v| v.is_finite()).collect();
    let n = seen.len();
    (n > 0).then(|| {
        let median = *seen.select_nth_unstable_by(n / 2, f32::total_cmp).1;
        (median, n as f32 / rows.len() as f32)
    })
}

/// Extract a dark trace on light paper from opaque RGBA8 pixels.
/// The caller should flatten transparent images on a white background.
pub fn extract(rgba: &[u8], w: usize, h: usize, sensitivity: u8) -> Option<Trace> {
    if !valid_dimensions(w, h) || rgba.len() != w * h * 4 {
        return None;
    }
    let (values, threshold) = brightness(rgba, w, h, sensitivity);
    let cols: Vec<_> = (0..w)
        .map(|x| stroke::runs(&values, w, h, x, threshold, 12))
        .collect();
    let mut rows = vec![f32::NAN; w];
    // Track disjoint spans separately so missing data remain explicit.
    let mut paths = vec![];
    let mut start = 0;
    for x in 0..=w {
        if x == w || cols[x].is_empty() {
            if x - start >= 3 {
                paths.push((start, follow(&cols[start..x])));
            }
            start = x + 1;
        }
    }
    let pen = stroke::pen_width(paths.iter().flat_map(|p| &p.1));
    for (start, path) in &paths {
        stroke::middle(path, pen, &mut rows[*start..start + path.len()]);
    }
    let (baseline, coverage) = level(&rows).unwrap_or((h as f32 / 2., 0.));
    Some(Trace {
        rows,
        baseline,
        pitch: grid::estimate(rgba, w, h, None),
        coverage,
    })
}
