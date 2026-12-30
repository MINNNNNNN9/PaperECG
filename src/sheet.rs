//! Geometry-based segmentation of aligned standard 12-lead printouts.
//! Names are assigned by conventional position. No OCR or diagnostic inference.
use crate::{extract, grid, valid_dimensions, Trace};

#[derive(Debug)]
pub struct Lead {
    pub x: usize,
    pub y: usize,
    pub height: usize,
    /// Nominal row before extending the search around high peaks.
    pub band: (usize, usize),
    pub trace: Trace,
}

#[derive(Debug)]
pub struct Sheet {
    pub row_count: usize,
    pub rhythm_rows: usize,
    pub pitch: Option<f32>,
    /// Column-major: I, II, III, aVR, aVL, aVF, V1 through V6.
    pub leads: Vec<Lead>,
}

// Remove isolated letters, dots and annotations while retaining long paths.
// An 8-neighbour flood fill handles diagonal strokes. 0=paper, 1=unseen ink,
// 2=in current component, 3=kept. Only one component queue is live at a time.
fn ink_mask(rgba: &[u8], w: usize, h: usize, sensitivity: u8) -> Vec<u8> {
    let limit = 80 + usize::from(sensitivity.min(100)) * 145 / 100;
    let mut mask: Vec<u8> = rgba
        .as_chunks::<4>()
        .0
        .iter()
        .map(|p| u8::from(usize::from(p[0].max(p[1]).max(p[2])) < limit))
        .collect();
    let mut queue = Vec::new();
    for seed in 0..mask.len() {
        if mask[seed] != 1 {
            continue;
        }
        queue.clear();
        queue.push(seed);
        mask[seed] = 2;
        let mut i = 0;
        let (mut left, mut right) = (w, 0);
        let (mut top, mut bottom) = (h, 0);
        while i < queue.len() {
            let p = queue[i];
            i += 1;
            let (x, y) = (p % w, p / w);
            left = left.min(x);
            right = right.max(x);
            top = top.min(y);
            bottom = bottom.max(y);
            for r in y.saturating_sub(1)..=(y + 1).min(h - 1) {
                for c in x.saturating_sub(1)..=(x + 1).min(w - 1) {
                    let k = r * w + c;
                    if mask[k] == 1 {
                        mask[k] = 2;
                        queue.push(k);
                    }
                }
            }
        }
        // Discard page frames and horizontal rules.
        let height = bottom - top + 1;
        let keep = if right - left >= w / 32 && height < h * 3 / 4 && height > 2 {
            3
        } else {
            0
        };
        for &p in &queue {
            mask[p] = keep;
        }
    }
    mask
}

// Count distinct columns with ink in a sliding vertical window. Each column
// votes once even at a steep QRS complex. This rejects sparse vertical peaks.
fn centers(mask: &[u8], w: usize, h: usize) -> Vec<usize> {
    let radius = (w / 115).max(2);
    let mut hits = vec![0usize; w];
    let mut active = 0;
    let mut scores = vec![0usize; h];
    for y in 0..h {
        for (x, hit) in hits.iter_mut().enumerate() {
            if mask[y * w + x] != 0 {
                if *hit == 0 {
                    active += 1;
                }
                *hit += 1;
            }
            if y > 2 * radius && mask[(y - 2 * radius - 1) * w + x] != 0 {
                *hit -= 1;
                if *hit == 0 {
                    active -= 1;
                }
            }
        }
        if y >= radius {
            scores[y - radius] = active;
        }
    }
    let mut candidates: Vec<_> = (0..h).filter(|&y| scores[y] * 100 >= w * 38).collect();
    candidates.sort_unstable_by_key(|&y| (std::cmp::Reverse(scores[y]), y));
    let mut peaks: Vec<usize> = Vec::new();
    for y in candidates {
        if peaks.iter().any(|p| p.abs_diff(y) < w / 28) {
            continue;
        }
        // Refine the position within the plateau using the ink median.
        let mut ys = vec![];
        for yy in y.saturating_sub(2 * radius)..=(y + 2 * radius).min(h - 1) {
            let count = mask[yy * w..(yy + 1) * w]
                .iter()
                .filter(|v| **v != 0)
                .count();
            ys.extend(std::iter::repeat_n(yy, count));
        }
        if !ys.is_empty() {
            peaks.push(ys[ys.len() / 2]);
        }
        if peaks.len() > 13 {
            break;
        }
    }
    peaks.sort_unstable();
    peaks
}

fn median(values: &mut [usize]) -> usize {
    let mid = values.len() / 2;
    *values.select_nth_unstable(mid).1
}

/// Detect aligned rows and split equal-duration columns. If `forced` is
/// 3, 6 or 12, treat the whole crop as a tightly framed grid of that height.
pub fn split_sheet(
    rgba: &[u8],
    w: usize,
    h: usize,
    sensitivity: u8,
    forced: usize,
) -> Option<Sheet> {
    if !valid_dimensions(w, h) || w < 160 || h < 60 || rgba.len() != w * h * 4 {
        return None;
    }
    let mut mask = ink_mask(rgba, w, h, sensitivity);
    let mut bands = vec![];
    let (n, rhythm, left, right) = if forced == 0 {
        let centers = centers(&mask, w, h);
        let n = match centers.len() {
            3 | 4 => 3,
            6 | 7 => 6,
            12 | 13 => 12,
            _ => return None,
        };
        let mut gaps: Vec<_> = centers.windows(2).map(|p| p[1] - p[0]).collect();
        let step = median(&mut gaps);
        if step < 12
            || gaps
                .iter()
                .any(|&g| g * 10 < step * 6 || g * 10 > step * 15)
        {
            return None;
        }
        let mut starts = vec![];
        let mut ends = vec![];
        for (r, &y) in centers.iter().take(n).enumerate() {
            let top = if r == 0 {
                y.saturating_sub(step / 2)
            } else {
                (centers[r - 1] + y) / 2
            };
            let end = if r + 1 < centers.len() {
                (y + centers[r + 1]) / 2
            } else {
                (y + step / 2).min(h)
            };
            if end < top + 12 {
                return None;
            }
            bands.push((top, end));
            let occupied = |x: usize| (top..end).any(|row| mask[row * w + x] != 0);
            starts.push((0..w).find(|&x| occupied(x))?);
            ends.push((0..w).rfind(|&x| occupied(x))? + 1);
        }
        let left = median(&mut starts);
        let right = median(&mut ends);
        if right < left + w / 2 {
            return None;
        }
        (n, centers.len() - n, left, right)
    } else {
        if !matches!(forced, 3 | 6 | 12) || h < 12 * forced {
            return None;
        }
        bands.extend((0..forced).map(|r| (r * h / forced, (r + 1) * h / forced)));
        (forced, 0, 0, w)
    };
    let nominal = bands.clone();
    // Extend a band past its midpoint for tall deflections where all rows
    // have distinct strokes. At crossings, keep the original band boundaries.
    if forced == 0 {
        let step = bands[0].1 - bands[0].0;
        let top = bands[0].0.saturating_sub(step / 2);
        let end = (bands[n - 1].1 + step / 2 + rhythm * step).min(h);
        let mut spans = Vec::new();
        for x in left..right {
            spans.clear();
            let mut y = top;
            while y < end {
                if mask[y * w + x] == 0 {
                    y += 1;
                    continue;
                }
                let begin = y;
                while y < end && mask[y * w + x] != 0 {
                    y += 1;
                }
                spans.push((begin, y));
            }
            let distinct = spans.len() == n + rhythm
                && spans
                    .iter()
                    .zip(&bands)
                    .all(|(&(a, b), &(u, v))| (a + b).abs_diff(u + v) < 2 * step);
            for (i, &(a, b)) in spans.iter().enumerate() {
                for yy in a..b {
                    let label = if distinct {
                        Some(i)
                    } else {
                        bands.iter().position(|&(u, v)| yy >= u && yy < v)
                    };
                    mask[yy * w + x] = label.map_or(0, |index| index as u8 + 1);
                }
            }
        }
        for (y, bottom) in &mut bands {
            *y = y.saturating_sub(step / 2).max(top);
            *bottom = (*bottom + step / 2).min(end);
        }
    }
    let cols = 12 / n;
    let mut leads = Vec::with_capacity(12);
    for c in 0..cols {
        let x = left + ((right - left) * c + cols / 2) / cols;
        let end = left + ((right - left) * (c + 1) + cols / 2) / cols;
        if end < x + 32 {
            return None;
        }
        for (r, &(y, bottom)) in bands.iter().enumerate() {
            let mut crop = Vec::with_capacity((end - x) * (bottom - y) * 4);
            for row in y..bottom {
                for i in row * w + x..row * w + end {
                    if mask[i] != 0 && (forced != 0 || mask[i] as usize == r + 1) {
                        crop.extend_from_slice(&rgba[i * 4..i * 4 + 4]);
                    } else {
                        crop.extend_from_slice(&[255; 4]);
                    }
                }
            }
            let trace = extract(&crop, end - x, bottom - y, sensitivity)?;
            leads.push(Lead {
                x,
                y,
                height: bottom - y,
                band: nominal[r],
                trace,
            });
        }
    }
    if forced == 0
        && leads
            .iter()
            .filter(|lead| lead.trace.coverage >= 0.50)
            .count()
            < 10
    {
        return None;
    }
    Some(Sheet {
        row_count: n,
        rhythm_rows: rhythm,
        pitch: grid::estimate(rgba, w, h),
        leads,
    })
}
