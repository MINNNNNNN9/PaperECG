//! Deterministic digitization of an isolated, horizontal rhythm strip.
//! Pixel coordinates refer to the image supplied to `extract`.
mod grid;
mod sheet;
pub use sheet::{split_sheet, Lead, Sheet};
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

// Cost is measured in pixel units. Links use the distance between runs, not
// just their centers: a steep QRS may span many pixels within a single column.
#[derive(Clone, Copy)]
struct Run {
    top: usize,
    end: usize,
    center: f32,
    penalty: f32,
    prev: usize,
}

fn column(pixels: &[u8], w: usize, h: usize, x: usize, threshold: u8) -> Vec<Run> {
    let mut runs = Vec::new();
    let mut y = 0;
    while y < h {
        if pixels[y * w + x] >= threshold {
            y += 1;
            continue;
        }
        let top = y;
        let mut mass = 0.;
        let mut moment = 0.;
        while y < h && pixels[y * w + x] < threshold {
            let ink = (threshold - pixels[y * w + x]) as f32;
            moment += ink * y as f32;
            mass += ink;
            y += 1;
        }
        if y - top > h * 9 / 10 {
            continue;
        }
        let penalty = 1.5 * (1. - mass / ((y - top) as f32 * threshold as f32));
        runs.push(Run {
            top,
            end: y,
            center: moment / mass,
            penalty,
            prev: 0,
        });
    }
    // Bound dynamic programming on densely patterned or invalid crops.
    if runs.len() > 12 {
        runs.sort_unstable_by(|a, b| a.penalty.total_cmp(&b.penalty));
        runs.truncate(12);
    }
    runs
}

fn follow(cols: &mut [Vec<Run>], rows: &mut [f32]) {
    if cols.is_empty() {
        return;
    }
    for i in 1..cols.len() {
        let (past, now) = cols.split_at_mut(i);
        for r in &mut now[0] {
            let mut best = f32::INFINITY;
            for (j, q) in past[i - 1].iter().enumerate() {
                let dist = r.top.saturating_sub(q.end) + q.top.saturating_sub(r.end);
                let score =
                    q.penalty + (dist as f32).min(32.) * 2. + (q.center - r.center).abs() * 0.04;
                if score < best {
                    best = score;
                    r.prev = j;
                }
            }
            r.penalty += best;
        }
    }
    let mut j = cols
        .last()
        .unwrap()
        .iter()
        .enumerate()
        .min_by(|a, b| a.1.penalty.total_cmp(&b.1.penalty))
        .unwrap()
        .0;
    for (x, col) in cols.iter().enumerate().rev() {
        let r = col[j];
        rows[x] = r.center;
        j = r.prev;
    }
}

/// Extract a dark trace on light paper from opaque RGBA8 pixels.
/// The caller should flatten transparent images on a white background.
pub fn extract(rgba: &[u8], w: usize, h: usize, sensitivity: u8) -> Option<Trace> {
    if !valid_dimensions(w, h) || rgba.len() != w * h * 4 {
        return None;
    }
    let pitch = grid::estimate(rgba, w, h);
    let mut values = Vec::with_capacity(w * h);
    let mut hist = [0usize; 256];
    for p in rgba.as_chunks::<4>().0 {
        // Brightest channel suppresses red (or blue) paper rulings.
        let v = p[0].max(p[1]).max(p[2]);
        hist[v as usize] += 1;
        values.push(v);
    }
    let mut count = 0;
    let paper = hist
        .iter()
        .position(|&n| {
            count += n;
            count >= w * h * 9 / 10
        })
        .unwrap_or(255);
    let threshold = paper.saturating_sub(165 - 135 * sensitivity.min(100) as usize / 100) as u8;
    let mut cols: Vec<_> = (0..w)
        .map(|x| column(&values, w, h, x, threshold))
        .collect();
    let mut rows = vec![f32::NAN; w];
    // Track disjoint spans separately so missing data remain explicit.
    let mut start = 0;
    for x in 0..=w {
        if x == w || cols[x].is_empty() {
            if x - start >= 3 {
                follow(&mut cols[start..x], &mut rows[start..x]);
            }
            start = x + 1;
        }
    }
    let mut sorted: Vec<_> = rows.iter().copied().filter(|v| v.is_finite()).collect();
    let n = sorted.len();
    let baseline = if n > 0 {
        *sorted.select_nth_unstable_by(n / 2, f32::total_cmp).1
    } else {
        h as f32 / 2.
    };
    Some(Trace {
        rows,
        baseline,
        pitch,
        coverage: n as f32 / w as f32,
    })
}
