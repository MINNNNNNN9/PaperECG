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

#[cfg(test)]
mod tests {
    use super::*;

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
