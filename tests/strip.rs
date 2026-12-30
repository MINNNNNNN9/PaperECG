use paperecg::{extract, Calibration};

fn strip(pitch: usize, trace: bool) -> Vec<u8> {
    let mut img = vec![];
    for y in 0..128 {
        for x in 0usize..800 {
            let signal = (64.0 + 24.0 * (x as f32 / 20.).sin()).round() as i32;
            let px = if trace && (y - signal).abs() <= 1 && !(420..430).contains(&x) {
                [37, 37, 37, 255]
            } else if x.is_multiple_of(pitch) || (y as usize).is_multiple_of(pitch) {
                [238, 165, 165, 255]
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
    for pitch in [4, 8, 13, 24] {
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
#[test]
fn empty_grid_is_not_a_signal() {
    let t = extract(&strip(10, false), 800, 128, 50).unwrap();
    assert_eq!(t.coverage, 0.);
    assert!(t.rows.iter().all(|y| y.is_nan()));
}
#[test]
fn neutral_paper_requires_manual_scale() {
    let mut img = strip(10, true);
    for p in img.as_chunks_mut::<4>().0 {
        p[1] = p[0];
        p[2] = p[0];
    }
    let t = extract(&img, 800, 128, 50).unwrap();
    assert!(t.pitch.is_none());
    assert!(t.coverage > 0.98);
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
