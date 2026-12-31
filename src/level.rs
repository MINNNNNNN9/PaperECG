//! Undo the small rotation of a page that was not placed straight.
use crate::{grid, valid_dimensions, MAX_PIXELS, MAX_SIDE};

#[derive(Debug)]
pub struct Page {
    /// Clockwise tilt that was removed, in degrees. Zero leaves pixels as is.
    pub angle: f32,
    pub w: usize,
    pub h: usize,
    pub rgba: Vec<u8>,
}

/// Level a page by its red grid. Pages without a clear grid are returned as is.
pub fn straighten(rgba: Vec<u8>, w: usize, h: usize) -> Option<Page> {
    if !valid_dimensions(w, h) || rgba.len() != w * h * 4 {
        return None;
    }
    // Below this the grid drifts by about a pixel across the page.
    let angle = grid::tilt(&rgba, w, h).filter(|a| a.abs() >= 0.03);
    Some(match angle {
        Some(angle) => rotate(&rgba, w, h, angle),
        None => Page {
            angle: 0.,
            w,
            h,
            rgba,
        },
    })
}

// Rotate about the center with bilinear sampling. The page grows to keep its
// corners. It is scaled down when that would exceed the working size.
fn rotate(rgba: &[u8], w: usize, h: usize, angle: f32) -> Page {
    let (sin, cos) = angle.to_radians().sin_cos();
    let (fw, fh) = (w as f32, h as f32);
    let (full_w, full_h) = (fw * cos + fh * sin.abs(), fh * cos + fw * sin.abs());
    let scale = (MAX_SIDE as f32 / full_w.max(full_h))
        .min((MAX_PIXELS as f32 / (full_w * full_h)).sqrt())
        .min(1.);
    let size = |v: f32| match scale < 1. {
        true => (v * scale) as usize,
        false => v.ceil() as usize,
    };
    let (out_w, out_h) = (size(full_w), size(full_h));
    let mut out = vec![255; out_w * out_h * 4];
    let inv_scale = 1. / scale;
    let step_x = cos * inv_scale;
    let step_y = sin * inv_scale;
    let half_w = out_w as f32 / 2.;
    let half_h = out_h as f32 / 2.;
    let src_cx = fw / 2. - 0.5;
    let src_cy = fh / 2. - 0.5;
    let dx0 = (0.5 - half_w) * inv_scale;
    for (oy, out_row) in out.chunks_exact_mut(out_w * 4).enumerate() {
        let dy = (oy as f32 + 0.5 - half_h) * inv_scale;
        let x_start = dx0 * cos - dy * sin + src_cx;
        let y_start = dx0 * sin + dy * cos + src_cy;
        for (ox, p) in out_row.as_chunks_mut::<4>().0.iter_mut().enumerate() {
            let ox = ox as f32;
            let x = x_start + ox * step_x;
            let y = y_start + ox * step_y;
            if x < 0. || y < 0. || x > fw - 1. || y > fh - 1. {
                continue;
            }
            let (x0, y0) = (x as usize, y as usize);
            let (tx, ty) = (x - x0 as f32, y - y0 as f32);
            let right = usize::from(x0 + 1 < w) * 4;
            let down = usize::from(y0 + 1 < h) * w * 4;
            let k = (y0 * w + x0) * 4;
            let (w00, w10) = ((1. - tx) * (1. - ty), tx * (1. - ty));
            let (w01, w11) = ((1. - tx) * ty, tx * ty);
            for (c, v) in p.iter_mut().enumerate().take(3) {
                let top = f32::from(rgba[k + c]) * w00 + f32::from(rgba[k + right + c]) * w10;
                let bottom = f32::from(rgba[k + down + c]) * w01
                    + f32::from(rgba[k + down + right + c]) * w11;
                *v = (top + bottom).round() as u8;
            }
        }
    }
    Page {
        angle,
        w: out_w,
        h: out_h,
        rgba: out,
    }
}

/// Rectify a perspective-distorted quadrilateral `[TL, TR, BR, BL]` into a flat
/// rectangle using an inverse 8-DOF homography and bilinear sampling.
/// Returns `None` if dimensions are invalid, any corner is out of bounds, or
/// the quadrilateral is not strictly convex clockwise.
pub fn warp_perspective(rgba: &[u8], w: usize, h: usize, corners: [(f32, f32); 4]) -> Option<Page> {
    if !valid_dimensions(w, h) || rgba.len() != w * h * 4 {
        return None;
    }
    let (fw, fh) = (w as f32, h as f32);
    for &(x, y) in &corners {
        if !x.is_finite() || !y.is_finite() || x < 0. || y < 0. || x > fw || y > fh {
            return None;
        }
    }
    // Require strictly convex clockwise quadrilateral in y-down image coords.
    for i in 0..4 {
        let a = corners[i];
        let b = corners[(i + 1) % 4];
        let c = corners[(i + 2) % 4];
        let cross = (b.0 - a.0) * (c.1 - b.1) - (b.1 - a.1) * (c.0 - b.0);
        if cross <= 1.0 {
            return None;
        }
    }
    let dist = |a: (f32, f32), b: (f32, f32)| (b.0 - a.0).hypot(b.1 - a.1);
    let raw_w = dist(corners[0], corners[1]).max(dist(corners[3], corners[2]));
    let raw_h = dist(corners[0], corners[3]).max(dist(corners[1], corners[2]));
    if raw_w < 32. || raw_h < 12. {
        return None;
    }
    let scale = (MAX_SIDE as f32 / raw_w.max(raw_h))
        .min((MAX_PIXELS as f32 / (raw_w * raw_h)).sqrt())
        .min(1.);
    let out_w = (raw_w * scale).round() as usize;
    let out_h = (raw_h * scale).round() as usize;
    if !valid_dimensions(out_w, out_h) {
        return None;
    }
    let dst = [
        (0.0f64, 0.0f64),
        ((out_w - 1) as f64, 0.0),
        ((out_w - 1) as f64, (out_h - 1) as f64),
        (0.0, (out_h - 1) as f64),
    ];
    let src = corners.map(|(x, y)| (f64::from(x), f64::from(y)));
    let hmat = solve_homography(dst, src)?;
    let mut out = vec![255; out_w * out_h * 4];
    for (oy, out_row) in out.chunks_exact_mut(out_w * 4).enumerate() {
        let v = oy as f64;
        for (ox, p) in out_row.as_chunks_mut::<4>().0.iter_mut().enumerate() {
            let u = ox as f64;
            let denom = hmat[6] * u + hmat[7] * v + 1.0;
            if denom.abs() < 1e-9 {
                continue;
            }
            let x = ((hmat[0] * u + hmat[1] * v + hmat[2]) / denom) as f32;
            let y = ((hmat[3] * u + hmat[4] * v + hmat[5]) / denom) as f32;
            if x < 0. || y < 0. || x > fw - 1. || y > fh - 1. {
                continue;
            }
            let (x0, y0) = (x as usize, y as usize);
            let (tx, ty) = (x - x0 as f32, y - y0 as f32);
            let right = usize::from(x0 + 1 < w) * 4;
            let down = usize::from(y0 + 1 < h) * w * 4;
            let k = (y0 * w + x0) * 4;
            let (w00, w10) = ((1. - tx) * (1. - ty), tx * (1. - ty));
            let (w01, w11) = ((1. - tx) * ty, tx * ty);
            for (c, val) in p.iter_mut().enumerate().take(3) {
                let top = f32::from(rgba[k + c]) * w00 + f32::from(rgba[k + right + c]) * w10;
                let bottom = f32::from(rgba[k + down + c]) * w01
                    + f32::from(rgba[k + down + right + c]) * w11;
                *val = (top + bottom).round() as u8;
            }
        }
    }
    Some(Page {
        angle: 0.,
        w: out_w,
        h: out_h,
        rgba: out,
    })
}

// Solve the 8-DOF projective mapping dst -> src with h[8] = 1 via Gaussian
// elimination with partial pivoting.
fn solve_homography(dst: [(f64, f64); 4], src: [(f64, f64); 4]) -> Option<[f64; 8]> {
    let mut a = [[0.0f64; 9]; 8];
    for i in 0..4 {
        let (u, v) = dst[i];
        let (x, y) = src[i];
        a[2 * i] = [u, v, 1.0, 0.0, 0.0, 0.0, -u * x, -v * x, x];
        a[2 * i + 1] = [0.0, 0.0, 0.0, u, v, 1.0, -u * y, -v * y, y];
    }
    for col in 0..8 {
        let pivot_row =
            (col..8).max_by(|&r1, &r2| a[r1][col].abs().total_cmp(&a[r2][col].abs()))?;
        if a[pivot_row][col].abs() < 1e-12 {
            return None;
        }
        a.swap(col, pivot_row);
        let pivot = a[col][col];
        for entry in &mut a[col][col..9] {
            *entry /= pivot;
        }
        for row in 0..8 {
            if row == col {
                continue;
            }
            let factor = a[row][col];
            if factor == 0.0 {
                continue;
            }
            for c in col..9 {
                a[row][c] -= factor * a[col][c];
            }
        }
    }
    let mut h = [0.0f64; 8];
    for (i, slot) in h.iter_mut().enumerate() {
        *slot = a[i][8];
        if !slot.is_finite() {
            return None;
        }
    }
    Some(h)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rectifies_trapezoid_grid_back_to_uniform_rectangle() {
        // Render a trapezoid (simulating a tilted phone photo) containing a
        // centered dark horizontal bar and verify it maps back to a flat bar.
        let (w, h) = (320, 200);
        let mut rgba = vec![255; w * h * 4];
        let corners = [(50.0, 30.0), (270.0, 30.0), (300.0, 170.0), (20.0, 170.0)];
        let dst = [(0.0, 0.0), (279.0, 0.0), (279.0, 139.0), (0.0, 139.0)];
        let fwd =
            solve_homography(corners.map(|(x, y)| (f64::from(x), f64::from(y))), dst).unwrap();
        for y in 0..h {
            for x in 0..w {
                let (u, v) = (x as f64, y as f64);
                let d = fwd[6] * u + fwd[7] * v + 1.0;
                let tx = (fwd[0] * u + fwd[1] * v + fwd[2]) / d;
                let ty = (fwd[3] * u + fwd[4] * v + fwd[5]) / d;
                if (0.0..=279.0).contains(&tx) && (67.0..=72.0).contains(&ty) {
                    let k = (y * w + x) * 4;
                    rgba[k..k + 3].fill(20);
                }
            }
        }
        let page = warp_perspective(&rgba, w, h, corners).unwrap();
        assert_eq!(page.w, 280);
        assert!(page.h >= 140 && page.h <= 145, "unexpected h={}", page.h);
        // Middle row across the entire width should be dark.
        let mid_y = page.h / 2;
        for x in 10..page.w - 10 {
            let luma = page.rgba[(mid_y * page.w + x) * 4];
            assert!(luma < 60, "expected dark bar at x={x}, got {luma}");
        }
    }

    #[test]
    fn rejects_non_convex_or_out_of_bounds_quad() {
        let (w, h) = (100, 100);
        let rgba = vec![255; w * h * 4];
        // Twisted bow-tie quad
        assert!(warp_perspective(
            &rgba,
            w,
            h,
            [(10., 10.), (90., 90.), (90., 10.), (10., 90.)]
        )
        .is_none());
        // Out of bounds
        assert!(warp_perspective(
            &rgba,
            w,
            h,
            [(-1., 10.), (90., 10.), (90., 90.), (10., 90.)]
        )
        .is_none());
    }

    // Scans at the size limit are scaled down instead of losing their corners.
    #[test]
    fn keeps_the_corners_of_the_largest_pages() {
        let (w, h) = (3400, 2350);
        let mut rgba = vec![255; w * h * 4];
        for (x0, y0) in [(0, 0), (w - 60, 0), (0, h - 60), (w - 60, h - 60)] {
            for y in y0..y0 + 60 {
                rgba[(y * w + x0) * 4..(y * w + x0 + 60) * 4].fill(0);
            }
        }
        let page = rotate(&rgba, w, h, 3.);
        assert!(valid_dimensions(page.w, page.h));
        let dark = page.rgba.as_chunks::<4>().0.iter().filter(|p| p[0] < 128);
        let scale = (page.w as f32 / (3400. * 0.99863 + 2350. * 0.05234)).powi(2);
        let share = dark.count() as f32 / (4. * 3600. * scale);
        assert!((share - 1.).abs() < 0.03, "{share} of the corners left");
    }

    #[test]
    fn incremental_rotation_matches_center_mapping() {
        let (w, h) = (120, 80);
        let mut rgba = vec![255; w * h * 4];
        // Horizontal dark bar across the middle.
        for x in 10..w - 10 {
            for y in h / 2 - 2..=h / 2 + 2 {
                let k = (y * w + x) * 4;
                rgba[k..k + 3].fill(20);
            }
        }
        let page = rotate(&rgba, w, h, -2.5);
        let cx = page.w / 2;
        let cy = page.h / 2;
        let center_luma = page.rgba[(cy * page.w + cx) * 4];
        assert!(
            center_luma < 40,
            "center pixel should stay dark: {center_luma}"
        );
        assert_eq!(page.rgba[(cy * page.w + cx) * 4 + 3], 255);
    }
}
