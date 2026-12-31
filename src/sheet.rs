//! Geometry-based segmentation of aligned standard 12-lead printouts.
//! Names are assigned by conventional position. No OCR or diagnostic inference.
use crate::stroke::{middle, pen_width, runs, Run};
use crate::{brightness, extract, grid, level, normalized_brightness, valid_dimensions, Trace};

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
    /// Full-width rhythm strips located below the primary leads (0 to 3).
    pub rhythms: Vec<Lead>,
}

// Remove isolated letters, dots and annotations while retaining long paths.
// An 8-neighbour flood fill handles diagonal strokes. 0=paper, 1=unseen ink,
// 2=in current component, 3=kept. Only one component queue is live at a time.
fn ink_mask(rgba: &[u8], w: usize, h: usize, sensitivity: u8) -> Vec<u8> {
    let limit = 80 + usize::from(sensitivity.min(100)) * 145 / 100;
    let mut mask: Vec<u8> = normalized_brightness(rgba, w, h)
        .into_iter()
        .map(|v| u8::from(usize::from(v) < limit))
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

// Ink of one row in one column. Crossing lines merge into a shared run.
#[derive(Clone, Copy)]
struct Ink {
    run: Run,
    shared: bool,
}

// Exact minimum-cost 1-to-1 assignment of `n` rows to `m >= n` columns.
fn hungarian(cost: &[f32], n: usize, m: usize) -> Vec<usize> {
    let mut u = vec![0.0f32; n + 1];
    let mut v = vec![0.0f32; m + 1];
    let mut p = vec![0usize; m + 1];
    let mut way = vec![0usize; m + 1];
    for i in 1..=n {
        p[0] = i;
        let mut j0 = 0usize;
        let mut minv = vec![f32::INFINITY; m + 1];
        let mut used = vec![false; m + 1];
        loop {
            used[j0] = true;
            let i0 = p[j0];
            let mut delta = f32::INFINITY;
            let mut j1 = 0usize;
            for j in 1..=m {
                if !used[j] {
                    let cur = cost[(i0 - 1) * m + (j - 1)] - u[i0] - v[j];
                    if cur < minv[j] {
                        minv[j] = cur;
                        way[j] = j0;
                    }
                    if minv[j] < delta {
                        delta = minv[j];
                        j1 = j;
                    }
                }
            }
            for j in 0..=m {
                if used[j] {
                    u[p[j]] += delta;
                    v[j] -= delta;
                } else {
                    minv[j] -= delta;
                }
            }
            j0 = j1;
            if p[j0] == 0 {
                break;
            }
        }
        loop {
            let j1 = way[j0];
            p[j0] = p[j1];
            j0 = j1;
            if j0 == 0 {
                break;
            }
        }
    }
    let mut assign = vec![0usize; n];
    for j in 1..=m {
        if p[j] != 0 {
            assign[p[j] - 1] = j - 1;
        }
    }
    assign
}

// Follow every printed row across the page at once.
//
// Tall deflections in dense layouts reach into the neighboring rows. Seeding
// each column with a joint 1-to-1 assignment breaks multi-row shift deadlocks
// when several adjacent leads peak together; alternating DP sweeps then enforce
// smooth continuity across merged vertical strokes.
fn follow_rows(cols: &[Vec<Run>], centers: &[usize], step: f32) -> Vec<Vec<Option<Ink>>> {
    const INNER_DIST: f32 = 2.4;
    const OUTER_DIST: f32 = 0.4;
    const DUMMY: f32 = 4.0;
    let n = centers.len();
    let mut claims: Vec<Vec<u16>> = cols.iter().map(|c| vec![0; c.len()]).collect();
    let mut paths: Vec<Vec<Option<usize>>> = vec![vec![None; cols.len()]; n];
    let mut cost = Vec::new();
    for (x, col) in cols.iter().enumerate() {
        let k = col.len();
        if k == 0 {
            continue;
        }
        let m = k + n;
        cost.clear();
        cost.resize(n * m, DUMMY);
        for (r, &center) in centers.iter().enumerate() {
            let c = center as f32;
            for (j, run) in col.iter().enumerate() {
                let away = (run.top as f32 - c).max(c - run.end as f32).max(0.) / step;
                cost[r * m + j] = if away > 2.5 {
                    1e4
                } else {
                    let tail = (away - 1.5).max(0.);
                    run.faint
                        + away.min(0.5) * INNER_DIST
                        + (away - 0.5).max(0.) * OUTER_DIST
                        + tail * tail * 2.0
                };
            }
        }
        let assign = hungarian(&cost, n, m);
        for (r, &j) in assign.iter().enumerate() {
            if j < k && cost[r * m + j] < DUMMY {
                paths[r][x] = Some(j);
                claims[x][j] += 1;
            }
        }
    }
    for sweep in 0..4 {
        let order: Vec<usize> = if sweep % 2 == 0 {
            (0..n).collect()
        } else {
            (0..n).rev().collect()
        };
        for row in order {
            let path = &mut paths[row];
            for (x, run) in path.iter().enumerate() {
                if let Some(j) = run {
                    claims[x][*j] -= 1;
                }
            }
            *path = follow_row(cols, &claims, centers[row] as f32, step, true);
            for (x, run) in path.iter().enumerate() {
                if let Some(j) = run {
                    claims[x][*j] += 1;
                }
            }
        }
    }
    if n >= 2 {
        refine_pairs(cols, &mut paths, &mut claims, centers, step);
    }
    paths
        .iter()
        .map(|path| {
            path.iter()
                .enumerate()
                .map(|(x, run)| {
                    run.map(|j| Ink {
                        run: cols[x][j],
                        shared: claims[x][j] > 1,
                    })
                })
                .collect()
        })
        .collect()
}

// Joint 2-row Viterbi refinement on localized conflict windows where adjacent
// rows share ink or leave nearby dark runs unclaimed. Solves both rows at once
// to break crossing/shift deadlocks that single-row sweeps cannot escape.
fn refine_pairs(
    cols: &[Vec<Run>],
    paths: &mut [Vec<Option<usize>>],
    claims: &mut [Vec<u16>],
    centers: &[usize],
    step: f32,
) {
    const INNER_DIST: f32 = 2.4;
    const OUTER_DIST: f32 = 0.4;
    const CLAIMED: f32 = 2.8;
    const OVERLAP: f32 = 1.8;
    const PAIR_SHARE: f32 = 3.5;
    const ORPHAN_BONUS: f32 = 1.2;
    const PAD: usize = 6;
    let w = cols.len();
    let n = centers.len();
    let pairs: Vec<usize> = (0..n - 1).chain((0..n - 1).rev()).collect();
    for a in pairs {
        let b = a + 1;
        let (ca, cb) = (centers[a] as f32, centers[b] as f32);
        // Only activate on columns where adjacent rows actually collide on a run.
        let active: Vec<bool> = (0..w)
            .map(|x| paths[a][x].is_some() && paths[a][x] == paths[b][x])
            .collect();
        let mut x = 0;
        while x < w {
            if !active[x] {
                x += 1;
                continue;
            }
            let start = x;
            while x < w
                && (active[x] || (x + 1 < w && active[x + 1]) || (x + 2 < w && active[x + 2]))
            {
                x += 1;
            }
            let x0 = start.saturating_sub(PAD);
            let x1 = (x + PAD).min(w - 1);
            if x1 <= x0 + 1 {
                continue;
            }
            let (Some(sa0), Some(sb0), Some(sa1), Some(sb1)) =
                (paths[a][x0], paths[b][x0], paths[a][x1], paths[b][x1])
            else {
                continue;
            };
            // Temporarily remove (a, b) from claims inside [x0..=x1].
            for col_x in x0..=x1 {
                if let Some(j) = paths[a][col_x] {
                    claims[col_x][j] -= 1;
                }
                if let Some(j) = paths[b][col_x] {
                    claims[col_x][j] -= 1;
                }
            }
            let len = x1 - x0 + 1;
            let mut states: Vec<Vec<(usize, usize)>> = Vec::with_capacity(len);
            let mut costs: Vec<Vec<f32>> = Vec::with_capacity(len);
            let mut backs: Vec<Vec<usize>> = Vec::with_capacity(len);
            let mut ok = true;
            for t in 0..len {
                let cx = x0 + t;
                let (cands_a, cands_b): (Vec<usize>, Vec<usize>) = if t == 0 {
                    (vec![sa0], vec![sb0])
                } else if t == len - 1 {
                    (vec![sa1], vec![sb1])
                } else {
                    let fa: Vec<usize> = (0..cols[cx].len())
                        .filter(|&j| {
                            let r = &cols[cx][j];
                            (r.top as f32 - ca).max(ca - r.end as f32).max(0.) / step <= 2.5
                        })
                        .collect();
                    let fb: Vec<usize> = (0..cols[cx].len())
                        .filter(|&j| {
                            let r = &cols[cx][j];
                            (r.top as f32 - cb).max(cb - r.end as f32).max(0.) / step <= 2.5
                        })
                        .collect();
                    (fa, fb)
                };
                if cands_a.is_empty() || cands_b.is_empty() || cands_a.len() * cands_b.len() > 64 {
                    ok = false;
                    break;
                }
                let mut st = Vec::with_capacity(cands_a.len() * cands_b.len());
                let mut ct = Vec::with_capacity(cands_a.len() * cands_b.len());
                let mut bk = Vec::with_capacity(cands_a.len() * cands_b.len());
                let own_single = |c: f32, j: usize| {
                    let r = &cols[cx][j];
                    let away = (r.top as f32 - c).max(c - r.end as f32).max(0.) / step;
                    let dist = away.min(0.5) * INNER_DIST + (away - 0.5).max(0.) * OUTER_DIST;
                    let taken = if claims[cx][j] > 0 {
                        if away > 0.5 {
                            CLAIMED
                        } else if away > 0.08 {
                            OVERLAP
                        } else {
                            0.
                        }
                    } else {
                        0.
                    };
                    (r.faint + dist + taken, away)
                };
                for &ja in &cands_a {
                    let (ea, away_a) = own_single(ca, ja);
                    for &jb in &cands_b {
                        let (eb, away_b) = own_single(cb, jb);
                        let mut emit = ea + eb;
                        if ja == jb {
                            let r = &cols[cx][ja];
                            let merged = (r.end - r.top) as f32 > step * 1.2;
                            if !merged && away_a > 0.08 && away_b > 0.08 {
                                emit += PAIR_SHARE;
                            }
                            if claims[cx][ja] == 0 {
                                emit -= ORPHAN_BONUS;
                            }
                        } else {
                            if claims[cx][ja] == 0 {
                                emit -= ORPHAN_BONUS;
                            }
                            if claims[cx][jb] == 0 {
                                emit -= ORPHAN_BONUS;
                            }
                        }
                        if t == 0 {
                            st.push((ja, jb));
                            ct.push(emit);
                            bk.push(0);
                        } else {
                            let prev_st = &states[t - 1];
                            let prev_ct = &costs[t - 1];
                            let ra = &cols[cx][ja];
                            let rb = &cols[cx][jb];
                            let mut best = (0usize, f32::INFINITY);
                            for (pi, &(pa, pb)) in prev_st.iter().enumerate() {
                                let qa = &cols[cx - 1][pa];
                                let qb = &cols[cx - 1][pb];
                                let la = ra.gap(qa).min(32.) * 2.
                                    + (qa.center - ra.center).abs() * 0.025;
                                let lb = rb.gap(qb).min(32.) * 2.
                                    + (qb.center - rb.center).abs() * 0.025;
                                let v = prev_ct[pi] + la + lb;
                                if v < best.1 {
                                    best = (pi, v);
                                }
                            }
                            st.push((ja, jb));
                            ct.push(best.1 + emit);
                            bk.push(best.0);
                        }
                    }
                }
                states.push(st);
                costs.push(ct);
                backs.push(bk);
            }
            if ok {
                let mut cur = 0usize;
                for t in (0..len).rev() {
                    let (ja, jb) = states[t][cur];
                    paths[a][x0 + t] = Some(ja);
                    paths[b][x0 + t] = Some(jb);
                    cur = backs[t][cur];
                }
            }
            // Restore claims inside [x0..=x1].
            for col_x in x0..=x1 {
                if let Some(j) = paths[a][col_x] {
                    claims[col_x][j] += 1;
                }
                if let Some(j) = paths[b][col_x] {
                    claims[col_x][j] += 1;
                }
            }
        }
    }
}

// Cheapest path for one row. The last state of each column means no ink.
fn follow_row(
    cols: &[Vec<Run>],
    claims: &[Vec<u16>],
    center: f32,
    step: f32,
    shared: bool,
) -> Vec<Option<usize>> {
    // Per column. Faint ink costs up to 1.5, so even a pale line beats a gap.
    // Unclaimed excursions (tall QRS peaks or baseline drift) stay cheaper than
    // a gap, while ink already claimed by another row does not.
    const MISSING: f32 = 2.5;
    const INNER_DIST: f32 = 2.4;
    const OUTER_DIST: f32 = 0.4;
    const CLAIMED: f32 = 2.8;
    const OVERLAP: f32 = 1.8;
    // Once for each start or end of a gap.
    const LIFT: f32 = 24.;
    let own = |x: usize, j: usize| {
        let r = &cols[x][j];
        let away = (r.top as f32 - center).max(center - r.end as f32).max(0.) / step;
        if away > 2.5 {
            return f32::INFINITY;
        }
        let dist = away.min(0.5) * INNER_DIST + (away - 0.5).max(0.) * OUTER_DIST;
        // A line belongs to the row it runs along, whoever claimed it first.
        let taken = if shared && claims[x][j] > 0 {
            if away > 0.5 {
                CLAIMED
            } else if away > 0.08 {
                OVERLAP
            } else {
                0.
            }
        } else {
            0.
        };
        r.faint + dist + taken
    };
    let mut cost: Vec<f32> = (0..cols[0].len()).map(|j| own(0, j)).collect();
    cost.push(MISSING);
    let mut back: Vec<Vec<usize>> = vec![];
    for x in 1..cols.len() {
        let past = &cols[x - 1];
        let blank = cost[past.len()];
        let mut next = vec![];
        let mut links = vec![];
        for (j, r) in cols[x].iter().enumerate() {
            let mut best = (past.len(), blank + LIFT);
            let here = own(x, j);
            if here.is_infinite() {
                links.push(best.0);
                next.push(here);
                continue;
            }
            for (i, q) in past.iter().enumerate() {
                let link = r.gap(q).min(32.) * 2. + (q.center - r.center).abs() * 0.04;
                if cost[i] + link < best.1 {
                    best = (i, cost[i] + link);
                }
            }
            links.push(best.0);
            next.push(best.1 + here);
        }
        let mut best = (past.len(), blank);
        for (i, c) in cost.iter().enumerate().take(past.len()) {
            if c + LIFT < best.1 {
                best = (i, c + LIFT);
            }
        }
        links.push(best.0);
        next.push(best.1 + MISSING);
        back.push(links);
        cost = next;
    }
    let mut j = (0..cost.len())
        .min_by(|&a, &b| cost[a].total_cmp(&cost[b]))
        .unwrap();
    let mut path = vec![None; cols.len()];
    for x in (0..cols.len()).rev() {
        path[x] = (j < cols[x].len()).then_some(j);
        if x > 0 {
            j = back[x - 1][j];
        }
    }
    path
}

// Pen position per column for each followed row.
fn trace_rows(paths: &[Vec<Option<Ink>>]) -> Vec<Vec<f32>> {
    let own = paths.iter().flatten().flatten().filter(|ink| !ink.shared);
    let pen = pen_width(own.map(|ink| &ink.run));
    paths
        .iter()
        .map(|path| {
            let mut rows = vec![f32::NAN; path.len()];
            let mut start = 0;
            for part in path.split(Option::is_none) {
                let mut part: Vec<Ink> = part.iter().flatten().copied().collect();
                if part.len() >= 3 {
                    separate(&mut part, pen);
                    let part: Vec<_> = part.iter().map(|ink| ink.run).collect();
                    middle(&part, pen, &mut rows[start..start + part.len()]);
                }
                start += part.len() + 1;
            }
            rows
        })
        .collect()
}

// A shared run covers more than this row's line. Continue the line from the
// nearest columns where it stands alone, but stay on the ink.
fn separate(part: &mut [Ink], pen: f32) {
    let mut x = 0;
    while x < part.len() {
        if !part[x].shared {
            x += 1;
            continue;
        }
        let start = x;
        while x < part.len() && part[x].shared {
            x += 1;
        }
        let before = start.checked_sub(1).map(|i| part[i].run.center);
        let after = part.get(x).map(|ink| ink.run.center);
        let (Some(a), Some(b)) = (before.or(after), after.or(before)) else {
            return;
        };
        for (k, ink) in part[start..x].iter_mut().enumerate() {
            let t = (k + 1) as f32 / (x - start + 1) as f32;
            let run = &mut ink.run;
            let half = (pen - 1.) / 2.;
            let (low, high) = (run.top as f32 + half, run.end as f32 - 1. - half);
            if low < high {
                run.center = (a * (1. - t) + b * t).clamp(low, high);
                run.top = (run.center - half).round() as usize;
                run.end = run.top + pen as usize;
            }
        }
    }
}

// Share of the signal that violates `sum(factor * row) = 0` around each median.
fn imbalance(rows: &[Vec<f32>], terms: [(usize, f32); 3], from: usize, to: usize) -> f32 {
    let term = |i: usize| {
        let (r, factor) = terms[i];
        let part = &rows[r][from..to];
        let zero = level(part).map_or(0., |l| l.0);
        part.iter().map(move |y| (y - zero) * factor)
    };
    let (mut rest, mut total, mut seen) = (0., 0., 0);
    for ((a, b), c) in term(0).zip(term(1)).zip(term(2)) {
        let v = [a, b, c];
        if v.iter().all(|v| v.is_finite()) {
            rest += (a + b + c).powi(2);
            total += v.iter().map(|v| v * v).sum::<f32>();
            seen += 1;
        }
    }
    // Too little evidence never counts as a match.
    if seen * 2 < to - from || total <= 0. {
        return f32::INFINITY;
    }
    rest / total
}

// Number of primary rows, from the fixed relations between simultaneous limb
// leads: I - II + III = 0, aVR + aVL + aVF = 0, I + II + 2 aVR = 0 and
// II + III - 2 aVF = 0.
//
// This separates 6 x 2 from 3 x 4 above three rhythm strips. It also catches a
// page whose top row was cropped or missed, where all names would be wrong.
fn primary_rows(rows: &[Vec<f32>]) -> Option<usize> {
    let w = rows[0].len();
    let inset = w / 50;
    let fits = |from: usize, to: usize, relations: &[[(usize, f32); 3]]| {
        relations
            .iter()
            .map(|&terms| imbalance(rows, terms, from + inset, to - inset))
            .fold(0., f32::max)
    };
    const EINTHOVEN: [(usize, f32); 3] = [(0, 1.), (1, -1.), (2, 1.)];
    const fn augmented(r: usize) -> [(usize, f32); 3] {
        [(r, 1.), (r + 1, 1.), (r + 2, 1.)]
    }
    let three = || fits(0, w / 4, &[EINTHOVEN]).max(fits(w / 4, w / 2, &[augmented(0)]));
    let stacked = |width: usize| {
        let right = [(0, 1.), (1, 1.), (3, 2.)];
        fits(0, width, &[EINTHOVEN, augmented(3), right])
    };
    // Without lead I, the others move up by one row.
    let beheaded = |width: usize| {
        let left = [(0, 1.), (1, -2.), (3, -2.)];
        let foot = [(0, 1.), (1, 1.), (4, -2.)];
        fits(0, width, &[augmented(2), left, foot])
    };
    // How well the arrangement fits, and how well the next best one does.
    let (n, fit, other) = match rows.len() {
        3 | 4 => (3, three(), f32::INFINITY),
        5 => (3, three(), beheaded(w / 2) * 0.8),
        6 => {
            let (three, six) = (three(), stacked(w / 2));
            if three < six {
                (3, three, (six * 0.5).min(beheaded(w / 2) * 0.8))
            } else {
                (6, six, (three * 0.5).min(beheaded(w / 2) * 0.8))
            }
        }
        7 => (6, stacked(w / 2), beheaded(w / 2) * 0.8),
        12 | 13 => (12, stacked(w), beheaded(w) * 0.8),
        _ => return None,
    };
    (fit < 0.35 && fit < other).then_some(n)
}

/// Number of traces that span the page, one above the other. More than one is
/// not a single strip, even when the arrangement of the leads is unknown.
pub fn count_rows(rgba: &[u8], w: usize, h: usize, sensitivity: u8) -> usize {
    if !valid_dimensions(w, h) || rgba.len() != w * h * 4 {
        return 0;
    }
    centers(&ink_mask(rgba, w, h, sensitivity), w, h).len()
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
    if forced != 0 {
        return split_evenly(rgba, w, h, sensitivity, forced);
    }
    let mask = ink_mask(rgba, w, h, sensitivity);
    let centers = centers(&mask, w, h);
    if !matches!(centers.len(), 3..=7 | 12 | 13) {
        return None;
    }
    let mut gaps: Vec<_> = centers.windows(2).map(|p| p[1] - p[0]).collect();
    let step = median(&mut gaps);
    if step < 12
        || gaps
            .iter()
            .any(|&g| g * 10 < step * 6 || g * 10 > step * 15)
    {
        return None;
    }
    let mut bands = vec![];
    let mut starts = vec![];
    let mut ends = vec![];
    for (r, &y) in centers.iter().enumerate() {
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
    let (mut values, threshold) = brightness(rgba, w, h, sensitivity);
    for (v, &m) in values.iter_mut().zip(&mask) {
        if m == 0 {
            *v = 255;
        }
    }
    let cols: Vec<_> = (left..right)
        .map(|x| runs(&values, w, h, x, threshold, 3 * centers.len()))
        .collect();
    let rows = trace_rows(&follow_rows(&cols, &centers, step as f32));
    let n = primary_rows(&rows)?;
    let count = 12 / n;
    let make_lead = |part: &[f32], band: (usize, usize), x: usize| {
        // Keep half a row of context and all of the trace.
        let seen = part.iter().filter(|v| v.is_finite());
        let (top, end) = seen.fold((h as f32, 0f32), |(a, b), &v| (a.min(v), b.max(v)));
        let y = (band.0.saturating_sub(step / 2)).min((top as usize).saturating_sub(3));
        let bottom = (band.1 + step / 2).max(end as usize + 4).min(h);
        let trace: Vec<f32> = part.iter().map(|v| v - y as f32).collect();
        let (baseline, coverage) = level(&trace).unwrap_or(((bottom - y) as f32 / 2., 0.));
        Lead {
            x,
            y,
            height: bottom - y,
            band,
            trace: Trace {
                rows: trace,
                baseline,
                pitch: None,
                coverage,
            },
        }
    };
    let mut leads = Vec::with_capacity(12);
    for c in 0..count {
        let from = ((right - left) * c + count / 2) / count;
        let to = ((right - left) * (c + 1) + count / 2) / count;
        if to < from + 32 {
            return None;
        }
        for (row, &band) in rows.iter().zip(&bands).take(n) {
            leads.push(make_lead(&row[from..to], band, left + from));
        }
    }
    if leads.iter().filter(|l| l.trace.coverage >= 0.50).count() < 10 {
        return None;
    }
    let rhythms: Vec<Lead> = rows
        .iter()
        .zip(&bands)
        .skip(n)
        .map(|(row, &band)| make_lead(row, band, left))
        .collect();
    Some(Sheet {
        row_count: n,
        rhythm_rows: rhythms.len(),
        pitch: grid::estimate(rgba, w, h, Some((right - left, step))),
        leads,
        rhythms,
    })
}

// The user framed the 12 cells and named the layout. Cut without detection.
fn split_evenly(rgba: &[u8], w: usize, h: usize, sensitivity: u8, n: usize) -> Option<Sheet> {
    if !matches!(n, 3 | 6 | 12) || h < 12 * n {
        return None;
    }
    let mask = ink_mask(rgba, w, h, sensitivity);
    let count = 12 / n;
    let mut leads = Vec::with_capacity(12);
    for c in 0..count {
        let (x, end) = (
            (w * c + count / 2) / count,
            (w * (c + 1) + count / 2) / count,
        );
        for r in 0..n {
            let (y, bottom) = (r * h / n, (r + 1) * h / n);
            let mut crop = Vec::with_capacity((end - x) * (bottom - y) * 4);
            for row in y..bottom {
                for i in row * w + x..row * w + end {
                    if mask[i] != 0 {
                        crop.extend_from_slice(&rgba[i * 4..i * 4 + 4]);
                    } else {
                        crop.extend_from_slice(&[255; 4]);
                    }
                }
            }
            leads.push(Lead {
                x,
                y,
                height: bottom - y,
                band: (y, bottom),
                trace: extract(&crop, end - x, bottom - y, sensitivity)?,
            });
        }
    }
    Some(Sheet {
        row_count: n,
        rhythm_rows: 0,
        pitch: grid::estimate(rgba, w, h, Some((w, h / n))),
        leads,
        rhythms: Vec::new(),
    })
}
