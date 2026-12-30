use paperecg::split_sheet;

// Narrow connected test paths at different offsets with nonzero margins.
fn page(rows: usize) -> Vec<u8> {
    let mut pixels = vec![255; 1000 * 800 * 4];
    for r in 0..rows {
        for x in 40..960 {
            let y = 60 + r * 56 + ((x as f32 / 9.).sin() * 4. + 4.) as usize;
            for v in y..y + 2 {
                pixels[(v * 1000 + x) * 4..(v * 1000 + x) * 4 + 3].fill(20);
            }
        }
    }
    pixels
}

#[test]
fn detects_all_layouts_including_extra_rhythm() {
    for n in [3, 6, 12] {
        for extra in [0, 1] {
            let img = page(n + extra);
            let sheet = split_sheet(&img, 1000, 800, 50, 0).unwrap();
            assert_eq!((sheet.row_count, sheet.rhythm_rows), (n, extra));
            assert_eq!(sheet.leads.len(), 12);
            assert!(sheet.pitch.is_none());
            for (idx, l) in sheet.leads.iter().enumerate() {
                assert_eq!(l.x, 40 + (idx / n) * (920 / (12 / n)));
                let expected = 64 + 56 * (idx % n);
                assert!((l.band.0..l.band.1).contains(&expected));
                assert!(l.trace.coverage > 0.99);
                assert_eq!(l.trace.rows.len(), 920 / (12 / n));
            }
        }
    }
}

#[test]
fn rejects_bad_input_and_unsupported_counts() {
    for n in [0, 1, 2, 5, 8] {
        assert!(split_sheet(&page(n), 1000, 800, 50, 0).is_none());
    }
    assert!(split_sheet(&[], 1000, 800, 50, 3).is_none());
    assert!(split_sheet(&page(3), 1000, 800, 50, 9).is_none());
}

#[test]
fn forced_grid_splits_a_tight_crop_and_preserves_blank_cells() {
    let mut image = vec![255; 800 * 360 * 4];
    for r in 0..3 {
        for x in 0..800 {
            if x >= 600 && r == 2 {
                continue;
            }
            let y = 60 + r * 120 + x / 100;
            image[(y * 800 + x) * 4..(y * 800 + x) * 4 + 3].fill(30);
        }
    }
    let grid = split_sheet(&image, 800, 360, 50, 3).unwrap();
    assert_eq!(grid.leads[10].x, 600);
    assert_eq!(grid.leads[10].band, (120, 240));
    assert_eq!(grid.leads[11].trace.coverage, 0.);
}
