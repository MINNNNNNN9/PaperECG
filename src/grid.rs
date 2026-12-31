//! Paper grid: tilt of the page and size of the 1 mm square.
//! Supports red, green, blue and grayscale grids while rejecting ambiguous or
//! anisotropically scaled rulings.

#[derive(Clone, Copy)]
enum Channel {
    Red,
    Green,
    Blue,
    Gray(u8),
}

fn red(p: &[u8; 4]) -> f32 {
    f32::from(p[0].saturating_sub(p[1].max(p[2])))
}

fn green(p: &[u8; 4]) -> f32 {
    f32::from(p[1].saturating_sub(p[0].max(p[2])))
}

fn blue(p: &[u8; 4]) -> f32 {
    f32::from(p[2].saturating_sub(p[0].max(p[1])))
}

fn percentile(hist: &[usize; 256], target: usize) -> usize {
    let mut count = 0;
    hist.iter()
        .position(|&c| {
            count += c;
            count >= target
        })
        .unwrap_or(255)
}

fn excess(hist: &[usize; 256], base: usize) -> f32 {
    hist.iter()
        .enumerate()
        .skip(base.saturating_add(5))
        .map(|(v, &c)| (v - base) as f32 * c as f32)
        .sum()
}

fn detect_channel(pixels: &[[u8; 4]]) -> Channel {
    let (mut hr, mut hg, mut hb, mut hl) =
        ([0usize; 256], [0usize; 256], [0usize; 256], [0usize; 256]);
    for p in pixels {
        hr[p[0].saturating_sub(p[1].max(p[2])) as usize] += 1;
        hg[p[1].saturating_sub(p[0].max(p[2])) as usize] += 1;
        hb[p[2].saturating_sub(p[0].max(p[1])) as usize] += 1;
        let luma = ((u16::from(p[0]) + u16::from(p[1]) + u16::from(p[2])) / 3) as usize;
        hl[luma] += 1;
    }
    let half = pixels.len() / 2;
    let r = excess(&hr, percentile(&hr, half));
    let g = excess(&hg, percentile(&hg, half));
    let b = excess(&hb, percentile(&hb, half));
    let best = [(Channel::Red, r), (Channel::Green, g), (Channel::Blue, b)]
        .into_iter()
        .max_by(|a, b| a.1.total_cmp(&b.1))
        .unwrap();
    if best.1 > pixels.len() as f32 * 0.5 {
        return best.0;
    }
    Channel::Gray(percentile(&hl, pixels.len() * 9 / 10) as u8)
}

impl Channel {
    fn is_colored(self) -> bool {
        !matches!(self, Channel::Gray(_))
    }

    fn tilt_ink(self, p: &[u8; 4]) -> f32 {
        match self {
            Channel::Red => red(p),
            Channel::Green => green(p),
            Channel::Blue => blue(p),
            Channel::Gray(_) => f32::from(255 - p[0].max(p[1]).max(p[2])),
        }
    }

    // For grayscale grids, ignore very dark pixels (black ECG ink) so steep
    // QRS complexes do not distort the grid projection.
    fn grid_ink(self, p: &[u8; 4]) -> f32 {
        match self {
            Channel::Red => red(p),
            Channel::Green => green(p),
            Channel::Blue => blue(p),
            Channel::Gray(paper) => {
                let luma = ((u16::from(p[0]) + u16::from(p[1]) + u16::from(p[2])) / 3) as u8;
                let drop = paper.saturating_sub(luma);
                if drop > 140 {
                    0.
                } else {
                    f32::from(drop)
                }
            }
        }
    }
}

const MAX_TILT: f32 = 5.;
const BAND: usize = 8;

/// Clockwise tilt of the grid in degrees, or None without a clear direction.
///
/// Rulings add up to sharp lines only when the page is projected along them.
/// Black and white copies use all ink, where the gray rulings still dominate.
pub(super) fn tilt(rgba: &[u8], w: usize, h: usize) -> Option<f32> {
    let pixels = rgba.as_chunks::<4>().0;
    let channel = detect_channel(pixels);
    let colored = channel.is_colored();
    let ink = |p: &[u8; 4]| channel.tilt_ink(p);
    let steps = (MAX_TILT / 0.05) as i32;
    let coarse =
        Bands::new(pixels, w, h, 1000, ink).scores((-steps..=steps).map(|i| i as f32 * 0.05));
    let near = sharpest(&coarse);
    let at_peak = coarse
        .iter()
        .min_by(|a, b| (a.angle - near).abs().total_cmp(&(b.angle - near).abs()))?;
    // On a printed grid, the rulings of both directions stand out at the same
    // angle. Leave pages without such a grid as they are. In black and white,
    // the traces themselves count too, so the evidence must be stronger.
    let (axis, both) = if colored { (2.5, 15.) } else { (3., 60.) };
    let clear = |value: fn(&Score) -> f32, factor: f32| {
        value(at_peak) > factor * typical(&coarse, value).max(f32::MIN_POSITIVE)
    };
    if near.abs() > MAX_TILT - 0.1
        || !clear(|s| s.vertical, axis)
        || !clear(|s| s.horizontal, axis)
        || !clear(Score::total, both)
    {
        return None;
    }
    let fine =
        Bands::new(pixels, w, h, 2000, ink).scores((-12..=12).map(|i| near + i as f32 * 0.01));
    Some(sharpest(&fine))
}

struct Score {
    angle: f32,
    vertical: f32,
    horizontal: f32,
}

impl Score {
    fn total(&self) -> f32 {
        self.vertical * self.horizontal
    }
}

fn typical(scores: &[Score], value: fn(&Score) -> f32) -> f32 {
    let mut sorted: Vec<_> = scores.iter().map(value).collect();
    let mid = sorted.len() / 2;
    *sorted.select_nth_unstable_by(mid, f32::total_cmp).1
}

// Shifts are whole pixels, so neighboring angles can tie. Take the middle.
fn sharpest(scores: &[Score]) -> f32 {
    let best = scores.iter().map(Score::total).fold(0., f32::max);
    let tied: Vec<_> = scores
        .iter()
        .filter(|s| s.total() >= best * 0.999)
        .collect();
    tied.iter().map(|s| s.angle).sum::<f32>() / tied.len() as f32
}

/// Narrow bands of the page, summed once and then shifted against each other.
struct Bands {
    vertical: Vec<Vec<f32>>,
    horizontal: Vec<Vec<f32>>,
}

impl Bands {
    fn new(
        pixels: &[[u8; 4]],
        w: usize,
        h: usize,
        size: usize,
        ink: impl Fn(&[u8; 4]) -> f32,
    ) -> Self {
        let f = w.max(h).div_ceil(size);
        let (cols, rows) = (w.div_ceil(f), h.div_ceil(f));
        let mut vertical = vec![vec![0f32; cols]; rows.div_ceil(BAND)];
        let mut horizontal = vec![vec![0f32; rows]; cols.div_ceil(BAND)];
        for (y, row) in pixels.chunks_exact(w).enumerate() {
            let y = y / f;
            for (x, p) in row.iter().enumerate() {
                let (x, v) = (x / f, ink(p));
                vertical[y / BAND][x] += v;
                horizontal[x / BAND][y] += v;
            }
        }
        Bands {
            vertical,
            horizontal,
        }
    }

    fn scores(&self, angles: impl Iterator<Item = f32>) -> Vec<Score> {
        let mut line = vec![];
        angles
            .map(|angle| {
                let slope = angle.to_radians().tan();
                Score {
                    angle,
                    vertical: sharpness(&self.vertical, slope, &mut line),
                    horizontal: sharpness(&self.horizontal, -slope, &mut line),
                }
            })
            .collect()
    }
}

// Squared steps of the profile after sliding each band along the slope.
//
// Rulings cover the whole page, unlike QRS complexes, baselines and text. The
// score is a low percentile over short sections, so a few sharp marks do not
// count.
fn sharpness(bands: &[Vec<f32>], slope: f32, line: &mut Vec<f32>) -> f32 {
    const SECTION: usize = 40;
    let n = bands[0].len();
    line.clear();
    line.resize(n, 0.);
    for (k, band) in bands.iter().enumerate() {
        let offset = (k as f32 - bands.len() as f32 / 2.) * BAND as f32;
        let shift = (offset * slope).round() as isize;
        let from = shift.clamp(0, n as isize) as usize;
        let to = (n as isize + shift).clamp(0, n as isize) as usize;
        // On very long, thin pages an outer band can leave the profile.
        if from >= to {
            continue;
        }
        let source = (from as isize - shift) as usize;
        for (sum, v) in line[from..to].iter_mut().zip(&band[source..]) {
            *sum += v;
        }
    }
    let mut sections: Vec<f32> = line
        .chunks(SECTION)
        .map(|part| part.windows(2).map(|v| (v[1] - v[0]).powi(2)).sum())
        .collect();
    let k = sections.len() * 3 / 10;
    *sections.select_nth_unstable_by(k, f32::total_cmp).1
}

/// Pixels per mm from vertical rulings, cross-checked against horizontal
/// rulings when both axes have clear grid evidence.
///
/// Evenly spaced lines alone cannot tell 1 mm from 5 mm. A result requires
/// either faint lines at the fifths between them or a stronger fifth line.
///
/// `sheet` holds the width of a 12-lead recording and the distance between its
/// rows. A complete printout is 250 mm wide, or 500 mm at double speed, which
/// settles cases that the lines leave open.
pub(super) fn estimate(
    rgba: &[u8],
    w: usize,
    h: usize,
    sheet: Option<(usize, usize)>,
) -> Option<f32> {
    let pixels = rgba.as_chunks::<4>().0;
    let channel = detect_channel(pixels);
    let mut profile_x = vec![0.; w];
    let mut profile_y = vec![0.; h];
    let inv_h = 1. / h as f32;
    let inv_w = 1. / w as f32;
    for (y, row) in pixels.chunks_exact(w).enumerate() {
        let mut row_sum = 0.;
        for (x, p) in row.iter().enumerate() {
            let v = channel.grid_ink(p);
            profile_x[x] += v;
            row_sum += v;
        }
        profile_y[y] = row_sum * inv_w;
    }
    for v in &mut profile_x {
        *v *= inv_h;
    }
    let px = estimate_axis(&profile_x, sheet)?;
    if let Some(py) = estimate_axis(&profile_y, None) {
        if (py / px - 1.).abs() > 0.04 {
            return None;
        }
    }
    Some(px)
}

fn estimate_axis(profile: &[f32], sheet: Option<(usize, usize)>) -> Option<f32> {
    let mean = profile.iter().sum::<f32>() / profile.len() as f32;
    let max = profile.iter().copied().fold(0., f32::max);
    if max - mean < 1.5 {
        return None;
    }
    // The low level includes minor lines. The high one isolates heavy lines
    // when minor lines are too faint to be found everywhere.
    [mean + 1., mean + (max - mean) * 0.4]
        .into_iter()
        .find_map(|level| pitch_at(profile, mean, level, sheet))
}

fn pitch_at(profile: &[f32], mean: f32, level: f32, sheet: Option<(usize, usize)>) -> Option<f32> {
    let w = profile.len();
    let mut peaks: Vec<(f32, f32)> = vec![];
    let mut i = 0;
    while i < w {
        if profile[i] < level {
            i += 1;
            continue;
        }
        let (mut sum, mut weighted) = (0., 0.);
        while i < w && profile[i] >= level {
            sum += profile[i] - mean;
            weighted += (profile[i] - mean) * i as f32;
            i += 1;
        }
        // Edge rulings can be truncated by a crop. Exclude their biased centers.
        let center = weighted / sum;
        if center > 1.5 && center < w as f32 - 2.5 {
            peaks.push((center, sum));
        }
    }
    if peaks.len() < 6 {
        return None;
    }
    let mut gaps: Vec<f32> = peaks.windows(2).map(|p| p[1].0 - p[0].0).collect();
    let m = gaps.len() / 2;
    let median = *gaps.select_nth_unstable_by(m, f32::total_cmp).1;
    if !(2.5..=500.).contains(&median) {
        return None;
    }
    let tol = (median * 0.15).max(0.9);
    let regular: Vec<_> = peaks
        .windows(2)
        .filter(|p| (p[1].0 - p[0].0 - median).abs() <= tol)
        .map(|p| (p[0].0, p[1].0))
        .collect();
    let total: f32 = regular.iter().map(|(a, b)| b - a).sum();
    if regular.len() * 5 < gaps.len() * 4 || total < w as f32 * 0.6 {
        return None;
    }
    let pitch = total / regular.len() as f32;
    let found = if has_fifths(profile, &regular) {
        Some(pitch / 5.)
    } else {
        (pitch <= 100. && has_heavy_fifth(&peaks, pitch)).then_some(pitch)
    };
    let Some((width, step)) = sheet else {
        return found;
    };
    let (width, step) = (width as f32, step as f32);
    if let Some(p) = found {
        return (100. ..=600.).contains(&(width / p)).then_some(p);
    }
    // Without support from other lines, only a complete page of usual size
    // can tell. A narrow crop of a 1 mm grid may look like a page with one
    // line per 5 mm. Rows are at least 12 mm apart, so they would then seem
    // to be 60 mm apart or more.
    let page = |p: f32, speeds: &[f32]| {
        let usual = speeds.iter().any(|mm| (width / p / mm - 1.).abs() <= 0.1);
        usual && (12. ..60.).contains(&(step / p))
    };
    if page(pitch, &[250., 500.]) {
        Some(pitch)
    } else {
        Some(pitch / 5.).filter(|&p| page(p, &[250.]))
    }
}

fn mean_and_error(values: &[f32]) -> (f32, f32) {
    let n = values.len() as f32;
    let mean = values.iter().sum::<f32>() / n;
    let var = values.iter().map(|v| (v - mean).powi(2)).sum::<f32>() / n;
    (mean, (var / n).sqrt())
}

// Are there fainter lines at 1/5, 2/5, 3/5 and 4/5 of the found spacing?
fn has_fifths(profile: &[f32], gaps: &[(f32, f32)]) -> bool {
    let at = |x: f32| {
        let i = x as usize;
        let t = x - i as f32;
        profile[i] * (1. - t) + profile[(i + 1).min(profile.len() - 1)] * t
    };
    if gaps[0].1 - gaps[0].0 < 12. {
        return false;
    }
    // Every one of the four lines must stand out. A single line halfway or
    // the shoulder of a thick line is not a 5 mm square.
    (1..5).all(|k| {
        let contrast: Vec<_> = gaps
            .iter()
            .map(|&(a, b)| {
                let x = |fifth: f32| at(a + (b - a) * fifth / 5.);
                let k = k as f32;
                // Stay clear of the shoulders of the heavy lines.
                x(k) - (x((k - 0.5).max(1.5)) + x((k + 0.5).min(3.5))) / 2.
            })
            .collect();
        let (mean, error) = mean_and_error(&contrast);
        mean > 0.15 && mean > 3. * error
    })
}

// Is every fifth line heavier than the four between?
fn has_heavy_fifth(peaks: &[(f32, f32)], pitch: f32) -> bool {
    let mut classes: [Vec<f32>; 5] = Default::default();
    let mut index = 0;
    for (i, &(x, weight)) in peaks.iter().enumerate() {
        if i > 0 {
            index += ((x - peaks[i - 1].0) / pitch).round() as usize;
        }
        classes[index % 5].push(weight);
    }
    if classes.iter().any(|c| c.len() < 2) {
        return false;
    }
    let stats = classes.map(|c| mean_and_error(&c));
    let (heavy, &(top, error)) = stats
        .iter()
        .enumerate()
        .max_by(|a, b| a.1 .0.total_cmp(&b.1 .0))
        .unwrap();
    stats
        .iter()
        .enumerate()
        .all(|(i, s)| i == heavy || top - s.0 > 3. * (error + s.1) && top > s.0 * 1.1)
}
