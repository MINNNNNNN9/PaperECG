use paperecg::{extract, Calibration};

// Every fifth ruling is heavier, as on ECG paper.
fn strip(pitch: usize, trace: bool) -> Vec<u8> {
    ruled_strip(pitch, trace, [238, 165, 165, 255], [245, 205, 205, 255])
}

fn ruled_strip(pitch: usize, trace: bool, heavy: [u8; 4], light: [u8; 4]) -> Vec<u8> {
    let mut img = vec![];
    for y in 0..128 {
        for x in 0usize..800 {
            let signal = (64.0 + 24.0 * (x as f32 / 20.).sin()).round() as i32;
            let px = if trace && (y - signal).abs() <= 1 && !(420..430).contains(&x) {
                [37, 37, 37, 255]
            } else if x.is_multiple_of(pitch * 5) || (y as usize).is_multiple_of(pitch * 5) {
                heavy
            } else if x.is_multiple_of(pitch) || (y as usize).is_multiple_of(pitch) {
                light
            } else {
                [254, 251, 246, 255]
            };
            img.extend(px);
        }
    }
    img
}

#[test]
fn recovers_grid_and_trace_preserving_gaps() {
    for pitch in [4, 8, 13] {
        let t = extract(&strip(pitch, true), 800, 128, 50).unwrap();
        assert!((t.pitch.unwrap() - pitch as f32).abs() < 0.1);
        assert!((t.coverage - 790. / 800.).abs() < 0.001);
        for (x, y) in t.rows.iter().enumerate() {
            if (420..430).contains(&x) {
                assert!(y.is_nan());
                continue;
            }
            let expected = 64. + 24. * (x as f32 / 20.).sin();
            assert!((y - expected).abs() <= 0.51);
        }
    }
}
// The old estimate took the 5 mm lines for 1 mm when minor lines were faint.
#[test]
fn faint_minor_lines_do_not_scale_the_page_fivefold() {
    for pitch in [6, 8, 13] {
        let img = ruled_strip(pitch, true, [238, 165, 165, 255], [254, 249, 245, 255]);
        let found = extract(&img, 800, 128, 50).unwrap().pitch.unwrap();
        assert!((found - pitch as f32).abs() < 0.1, "{found} for {pitch}");
    }
}
#[test]
fn identical_lines_require_manual_scale() {
    // Either every 1 mm or only every 5 mm: nothing on the paper tells which.
    let line = [238, 165, 165, 255];
    let img = ruled_strip(10, true, line, line);
    assert!(extract(&img, 800, 128, 50).unwrap().pitch.is_none());
    let img = ruled_strip(10, true, line, [254, 251, 246, 255]);
    assert!(extract(&img, 800, 128, 50).unwrap().pitch.is_none());
}
#[test]
fn keeps_the_height_of_narrow_peaks() {
    // Triangles drawn with a 5 px pen, 60 px high and 6 px wide at half height.
    let mut img = vec![255; 800 * 128 * 4];
    let curve = |x: f32| {
        let d = (x - (x / 80.).round() * 80.).abs();
        100. - 60. * (1. - d / 6.).max(0.)
    };
    for i in 0..8000 {
        let (cx, cy) = (i as f32 / 10., curve(i as f32 / 10.));
        for y in (cy - 3.) as usize..=(cy + 3.) as usize {
            for x in (cx - 3.).max(0.) as usize..=((cx + 3.) as usize).min(799) {
                if (x as f32 - cx).hypot(y as f32 - cy) <= 2.5 {
                    img[(y * 800 + x) * 4..(y * 800 + x) * 4 + 3].fill(20);
                }
            }
        }
    }
    let t = extract(&img, 800, 128, 50).unwrap();
    for peak in (80..=720).step_by(80) {
        let tip = t.rows[peak - 5..peak + 6]
            .iter()
            .copied()
            .fold(f32::MAX, f32::min);
        assert!((tip - 40.).abs() < 2., "tip at {tip}");
    }
    assert!((t.baseline - 100.).abs() < 0.6);
}
#[test]
fn separators_between_leads_are_not_peaks() {
    let mut img = vec![255; 800 * 128 * 4];
    for x in 0..800 {
        let rows = if (x + 1) % 200 < 2 { 40..90 } else { 64..67 };
        for y in rows {
            img[(y * 800 + x) * 4..(y * 800 + x) * 4 + 3].fill(20);
        }
    }
    let t = extract(&img, 800, 128, 50).unwrap();
    assert!(t.rows.iter().all(|y| (y - 65.).abs() < 1.));
}
#[test]
fn empty_grid_is_not_a_signal() {
    let t = extract(&strip(10, false), 800, 128, 50).unwrap();
    assert_eq!(t.coverage, 0.);
    assert!(t.rows.iter().all(|y| y.is_nan()));
}
#[test]
fn plain_paper_requires_manual_scale() {
    let white = [254, 254, 254, 255];
    let img = ruled_strip(10, true, white, white);
    let t = extract(&img, 800, 128, 50).unwrap();
    assert!(t.pitch.is_none());
    assert!(t.coverage > 0.98);
}

#[test]
fn recovers_gray_green_and_blue_grids() {
    let palettes = [
        ([165, 165, 165, 255], [212, 212, 212, 255]), // B&W copy
        ([165, 232, 165, 255], [208, 244, 208, 255]), // green grid
        ([165, 175, 238, 255], [205, 212, 246, 255]), // blue grid
    ];
    for (heavy, light) in palettes {
        for pitch in [6, 8, 10] {
            let img = ruled_strip(pitch, true, heavy, light);
            let t = extract(&img, 800, 128, 50).unwrap();
            let found = t.pitch.unwrap();
            assert!((found - pitch as f32).abs() < 0.1, "{found} for {pitch}");
            assert!(t.coverage > 0.98);
        }
        // Identical lines (no 1 mm / 5 mm distinction) must still be refused.
        let flat = ruled_strip(10, true, heavy, heavy);
        assert!(extract(&flat, 800, 128, 50).unwrap().pitch.is_none());
    }
}

#[test]
fn rejects_anisotropic_grid() {
    let (w, h, px, py) = (800, 400, 10usize, 8usize);
    let mut img = Vec::with_capacity(w * h * 4);
    for y in 0..h {
        for x in 0..w {
            let v_heavy = x.is_multiple_of(px * 5);
            let v_light = x.is_multiple_of(px);
            let h_heavy = y.is_multiple_of(py * 5);
            let h_light = y.is_multiple_of(py);
            let color = if v_heavy || h_heavy {
                [238, 165, 165, 255]
            } else if v_light || h_light {
                [245, 205, 205, 255]
            } else {
                [254, 251, 246, 255]
            };
            img.extend(color);
        }
    }
    assert!(extract(&img, w, h, 50).unwrap().pitch.is_none());
}
#[test]
fn dimensions_must_match_buffer() {
    for (w, h) in [(800, 128), (0, 4), (usize::MAX, 32), (8000, 8000)] {
        assert!(extract(&[], w, h, 50).is_none());
    }
}
#[test]
fn calibrates_units_polarity_and_missing_data() {
    let mut c = Calibration {
        pixels_per_mm: 8.,
        mm_per_second: 25.,
        mm_per_mv: 10.,
        baseline_y: 90.,
    };
    let data = c.samples(&[90., 10., 130., f32::NAN]).unwrap();
    assert_eq!(&data[..6], &[0., 0., 0.005, 1., 0.01, -0.5]);
    assert!(data[7].is_nan());
    c.mm_per_second = 0.;
    assert!(c.samples(&[]).is_none());
}
#[test]
fn ignores_disconnected_marks_above_curve() {
    let mut img = strip(8, true);
    for x in 100..200 {
        for y in 10..15 {
            img[(y * 800 + x) * 4..(y * 800 + x) * 4 + 3].fill(0);
        }
    }
    let t = extract(&img, 800, 128, 50).unwrap();
    assert!(t.rows[100..200].iter().all(|y| *y > 37.));
}

#[test]
fn recovers_trace_under_uneven_shadow() {
    let mut img = strip(8, true);
    for y in 0..128 {
        for x in 0..800 {
            // Strong left-to-right shadow down to 55% illumination.
            let shade = 1.0 - 0.45 * (x as f32 / 799.);
            let k = (y * 800 + x) * 4;
            for c in 0..3 {
                img[k + c] = (f32::from(img[k + c]) * shade).round() as u8;
            }
        }
    }
    let t = extract(&img, 800, 128, 50).unwrap();
    assert!(t.coverage > 0.98, "coverage was {}", t.coverage);
    for (x, y) in t.rows.iter().enumerate() {
        if (420..430).contains(&x) {
            assert!(y.is_nan());
            continue;
        }
        let expected = 64. + 24. * (x as f32 / 20.).sin();
        assert!((y - expected).abs() <= 1.0, "at {x}: {y} vs {expected}");
    }
}
