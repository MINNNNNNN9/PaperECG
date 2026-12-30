// Average red excess vertically. ECG ink is roughly neutral, so it
// contributes little even in columns that contain a large R peak.
pub(super) fn estimate(rgba: &[u8], w: usize, h: usize) -> Option<f32> {
    let mut red = vec![0.; w];
    for (i, p) in rgba.as_chunks::<4>().0.iter().enumerate() {
        red[i % w] += p[0].saturating_sub(p[1].max(p[2])) as f32;
    }
    for x in &mut red {
        *x /= h as f32;
    }
    let mean = red.iter().sum::<f32>() / w as f32;
    let mut peaks = Vec::new();
    let mut i = 0;
    while i < w {
        if red[i] < mean + 1. {
            i += 1;
            continue;
        }
        let mut sum = 0.;
        let mut weighted = 0.;
        while i < w && red[i] >= mean + 1. {
            sum += red[i] - mean;
            weighted += (red[i] - mean) * i as f32;
            i += 1;
        }
        // Edge rulings can be truncated by a crop. Exclude their biased centers.
        let center = weighted / sum;
        if center > 1.5 && center < w as f32 - 2.5 {
            peaks.push(center);
        }
    }
    if peaks.len() < 10 {
        return None;
    }
    let mut gaps: Vec<f32> = peaks.windows(2).map(|p| p[1] - p[0]).collect();
    let m = gaps.len() / 2;
    let median = *gaps.select_nth_unstable_by(m, f32::total_cmp).1;
    if !(2.5..=100.).contains(&median) {
        return None;
    }
    let tol = (median * 0.15).max(0.9);
    let mut total = 0.;
    let mut n = 0;
    for gap in &gaps {
        if (gap - median).abs() <= tol {
            total += gap;
            n += 1;
        }
    }
    if n * 5 < gaps.len() * 4 || total < w as f32 * 0.6 {
        return None;
    }
    Some(total / n as f32)
}
