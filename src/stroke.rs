//! Pen strokes seen one pixel column at a time.

/// Consecutive dark pixels in a column: rows `top..end`.
#[derive(Clone, Copy, Debug)]
pub(super) struct Run {
    pub top: usize,
    pub end: usize,
    /// Intensity-weighted middle.
    pub center: f32,
    /// Zero for black ink, 1.5 for barely visible ink.
    pub faint: f32,
}

/// Runs taller than this many pen widths can hide the tip of a peak.
const TIP: f32 = 3.;

impl Run {
    /// Blank rows between two runs. Zero when they touch.
    pub fn gap(&self, other: &Run) -> f32 {
        (self.top.saturating_sub(other.end) + other.top.saturating_sub(self.end)) as f32
    }
}

/// Dark runs of one column. `limit` bounds the work on patterned images.
pub(super) fn runs(
    pixels: &[u8],
    w: usize,
    h: usize,
    x: usize,
    threshold: u8,
    limit: usize,
) -> Vec<Run> {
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
        runs.push(Run {
            top,
            end: y,
            center: moment / mass,
            faint: 1.5 * (1. - mass / ((y - top) as f32 * threshold as f32)),
        });
    }
    if runs.len() > limit {
        runs.sort_unstable_by(|a, b| a.faint.total_cmp(&b.faint));
        runs.truncate(limit);
    }
    runs
}

/// Middle of the pen for each column of one continuous stroke.
///
/// The middle of a run is right on flat and sloped parts. At a sharp peak the
/// run also contains both flanks, which pulls the tip toward the baseline. The
/// outer edge still shows where the pen turned around, so measure tips there.
pub(super) fn middle(path: &[Run], pen: f32, rows: &mut [f32]) {
    for (y, run) in rows.iter_mut().zip(path) {
        *y = run.center;
    }
    let n = path.len();
    let radius = pen / 2.;
    let reach = radius.ceil() as usize + 1;
    if n <= 2 * reach {
        return;
    }
    // Positive sign for peaks and the upper edge, negative for troughs.
    for sign in [1., -1.] {
        let edge: Vec<f32> = path
            .iter()
            .map(|r| {
                if sign > 0. {
                    r.top as f32 - 0.5
                } else {
                    0.5 - r.end as f32
                }
            })
            .collect();
        for i in reach..n - reach {
            let run = &path[i];
            // Shorter runs are noise, where the middle is the best guess.
            if ((run.end - run.top) as f32) <= pen * TIP {
                continue;
            }
            // A pen turns within its own width. Take the middle of that turn.
            let around = &edge[i - reach..=i + reach];
            if around.iter().any(|&e| e < edge[i]) {
                continue;
            }
            let level = |k: &usize| edge[*k] <= edge[i] + 1.;
            let first = (i - reach..i).rev().take_while(level).last().unwrap_or(i);
            let last = (i + 1..=i + reach).take_while(level).last().unwrap_or(i);
            let centered = (first + last).abs_diff(2 * i) <= usize::from(last > i);
            let falls = |k: usize| sign * path[k].center > edge[i] + pen;
            // A flank leads away from the tip. A separator between leads sticks
            // out of the line in both directions instead.
            let far = |r: &Run| {
                if sign > 0. {
                    r.end as f32
                } else {
                    -(r.top as f32)
                }
            };
            let covers = |flank: &[Run]| flank.iter().any(|r| far(r) + pen >= far(run));
            if !centered
                || !falls(i - reach)
                || !falls(i + reach)
                || !(covers(&path[i - reach..first]) || covers(&path[last + 1..=i + reach]))
            {
                continue;
            }
            rows[i] = sign * (edge[i] + radius);
        }
    }
}

/// Typical height of a run, which is the pen width on flat parts.
pub(super) fn pen_width<'a>(runs: impl Iterator<Item = &'a Run>) -> f32 {
    let mut heights: Vec<_> = runs.map(|r| r.end - r.top).collect();
    if heights.is_empty() {
        return 1.;
    }
    let k = heights.len() * 2 / 5;
    *heights.select_nth_unstable(k).1 as f32
}
