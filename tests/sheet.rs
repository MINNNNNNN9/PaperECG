use paperecg::{count_rows, split_sheet, straighten};

const LIMB: [[f32; 3]; 2] = [[0.6, 1., 0.4], [-0.8, 0.1, 0.7]];

fn set(pixels: &mut [u8], w: usize, x: usize, y: usize, value: u8) {
    pixels[(y * w + x) * 4..(y * w + x) * 4 + 3].fill(value);
}

// Narrow connected test paths at different offsets with nonzero margins.
// Leads that share a column obey Einthoven's and Goldberger's equations.
fn page(primary: usize, rhythm: usize) -> Vec<u8> {
    let mut pixels = vec![255; 1000 * 800 * 4];
    let count = 12 / primary;
    for r in 0..primary + rhythm {
        for x in 40..960 {
            let lead = (x - 40) * count / 920 * primary + r;
            let height = match lead {
                _ if r >= primary => [1., -0.7, 0.9][r - primary],
                0..=5 => LIMB[lead / 3][lead % 3],
                _ => 0.8,
            };
            let y = 64. + r as f32 * 56. + (x as f32 / 9.).sin() * 10. * height;
            for v in y.round() as usize..y.round() as usize + 2 {
                set(&mut pixels, 1000, x, v, 20);
            }
        }
    }
    pixels
}

#[test]
fn detects_all_layouts_including_rhythm_strips() {
    for (n, extra) in [
        (3, 0),
        (3, 1),
        (3, 2),
        (3, 3),
        (6, 0),
        (6, 1),
        (12, 0),
        (12, 1),
    ] {
        let sheet = split_sheet(&page(n, extra), 1000, 800, 50, 0).unwrap();
        assert_eq!((sheet.row_count, sheet.rhythm_rows), (n, extra));
        assert_eq!(sheet.leads.len(), 12);
        assert_eq!(sheet.rhythms.len(), extra);
        assert!(sheet.pitch.is_none());
        for (idx, l) in sheet.leads.iter().enumerate() {
            assert_eq!(l.x, 40 + (idx / n) * (920 / (12 / n)));
            let expected = 64 + 56 * (idx % n);
            assert!((l.band.0..l.band.1).contains(&expected));
            assert!(l.trace.coverage > 0.99);
            assert_eq!(l.trace.rows.len(), 920 / (12 / n));
        }
        for (r, strip) in sheet.rhythms.iter().enumerate() {
            assert_eq!(strip.x, 40);
            let expected = 64 + 56 * (n + r);
            assert!((strip.band.0..strip.band.1).contains(&expected));
            assert!(strip.trace.coverage > 0.99);
            assert_eq!(strip.trace.rows.len(), 920);
        }
    }
}

// Six equal rows fit neither arrangement. Guessing would mislabel leads.
#[test]
fn refuses_six_rows_that_match_no_arrangement() {
    let mut pixels = vec![255; 1000 * 800 * 4];
    for r in 0..6 {
        for x in 40..960 {
            let y = 64. + r as f32 * 56. + (x as f32 / 9.).sin() * 10.;
            for v in y as usize..y as usize + 2 {
                set(&mut pixels, 1000, x, v, 20);
            }
        }
    }
    assert!(split_sheet(&pixels, 1000, 800, 50, 0).is_none());
}

#[test]
fn rejects_bad_input_and_unsupported_counts() {
    let full = page(12, 0);
    for n in [0, 1, 2, 8] {
        let mut img = full.clone();
        img[(36 + n * 56) * 1000 * 4..].fill(255);
        assert!(split_sheet(&img, 1000, 800, 50, 0).is_none(), "{n} rows");
    }
    assert!(split_sheet(&[], 1000, 800, 50, 3).is_none());
    assert!(split_sheet(&page(3, 0), 1000, 800, 50, 9).is_none());
}

// Without its first row, every remaining lead would get a wrong name.
#[test]
fn refuses_a_page_without_its_first_row() {
    for (n, extra) in [(3, 1), (3, 2), (3, 3), (6, 0), (6, 1), (12, 1)] {
        let mut img = page(n, extra);
        img[..92 * 1000 * 4].fill(255);
        assert!(
            split_sheet(&img, 1000, 800, 50, 0).is_none(),
            "{n} + {extra}"
        );
        assert_eq!(count_rows(&img, 1000, 800, 50), n + extra - 1);
    }
}

// Equal lines may be 1 or 5 mm apart. Only the size of the page can tell.
#[test]
fn equal_lines_need_a_page_of_usual_size() {
    let pitch = |n: usize, lines: usize| {
        let mut img = page(n, 0);
        for y in 0..800 {
            for x in (0..1000).step_by(lines) {
                let i = (y * 1000 + x) * 4;
                if img[i] == 255 {
                    img[i + 1..i + 3].fill(170);
                }
            }
        }
        split_sheet(&img, 1000, 800, 50, 0).unwrap().pitch
    };
    for n in [3, 6, 12] {
        // 230 mm with one line per 1 mm or per 5 mm.
        assert!((pitch(n, 4).unwrap() - 4.).abs() < 0.02);
        assert!((pitch(n, 20).unwrap() - 4.).abs() < 0.02);
        // Crops of 153, 115 and 92 mm on a 1 mm grid.
        for lines in [6, 8, 10] {
            assert_eq!(pitch(n, lines), None, "{n} rows, {lines} px");
        }
    }
}

// A spike of the lower row passes through the line above and back.
#[test]
fn tall_peak_crosses_the_neighboring_row() {
    let mut img = page(12, 0);
    let (row, line) = (64 + 56 * 7, 64 + 56 * 6);
    for x in 470..530 {
        for y in 0..800 {
            if (line - 28..row + 28).contains(&y) {
                set(&mut img, 1000, x, y, 255);
            }
        }
    }
    let height = |x: usize| 80. * (1. - (x as f32 - 500.).abs() / 8.).max(0.);
    for x in 470..530usize {
        let (a, b) = (height(x), height(x + 1));
        let y = |v: f32| (row as f32 - v).round() as usize;
        for v in y(a.max(b))..y(a.min(b)) + 2 {
            // The pen is two pixels wide in both directions.
            set(&mut img, 1000, x, v, 20);
            set(&mut img, 1000, x + 1, v, 20);
        }
        for v in line..line + 2 {
            set(&mut img, 1000, x, v, 20);
        }
    }
    let sheet = split_sheet(&img, 1000, 800, 50, 0).unwrap();
    let at = |lead: usize, x: usize| {
        let l = &sheet.leads[lead];
        l.trace.rows[x - l.x] + l.y as f32
    };
    let top = (480..520).map(|x| at(7, x)).fold(f32::MAX, f32::min);
    assert!((top - (row as f32 - 80.)).abs() < 4., "peak at {top}");
    for x in 480..520 {
        assert!(
            (at(6, x) - line as f32).abs() < 3.,
            "row left its line at {x}"
        );
    }
}

fn ruled(w: usize, h: usize, degrees: f32, ruling: [u8; 3]) -> Vec<u8> {
    let (sin, cos) = degrees.to_radians().sin_cos();
    let mut img = Vec::with_capacity(w * h * 4);
    for y in 0..h {
        for x in 0..w {
            let (dx, dy) = (x as f32 - w as f32 / 2., y as f32 - h as f32 / 2.);
            let (u, v) = (dx * cos + dy * sin, dy * cos - dx * sin);
            let near = |t: f32, p: f32| (t - (t / p).round() * p).abs();
            let light = |c: u8| c + (255 - c) / 2;
            let px = if near(u, 40.) < 1. || near(v, 40.) < 1. {
                ruling
            } else if near(u, 8.) < 0.5 || near(v, 8.) < 0.5 {
                ruling.map(light)
            } else {
                [255; 3]
            };
            img.extend([px[0], px[1], px[2], 255]);
        }
    }
    img
}

#[test]
fn levels_red_and_gray_grids() {
    for ruling in [[230, 130, 130], [150; 3]] {
        for degrees in [-4.2, -1., -0.25, 0.25, 0.7, 3.1] {
            let page = straighten(ruled(1200, 700, degrees, ruling), 1200, 700).unwrap();
            assert!(
                (page.angle - degrees).abs() < 0.05,
                "{} {degrees}",
                page.angle
            );
            assert!(page.w >= 1200 && page.h >= 700);
            assert_eq!(page.rgba.len(), page.w * page.h * 4);
        }
        let upright = ruled(1200, 700, 0., ruling);
        let page = straighten(upright.clone(), 1200, 700).unwrap();
        assert_eq!((page.angle, page.w, page.h), (0., 1200, 700));
        assert_eq!(page.rgba, upright);
    }
}

#[test]
fn accepts_very_long_and_thin_pages() {
    for (w, h) in [(2500, 100), (60, 1600), (8192, 12), (32, 8192), (1000, 43)] {
        for degrees in [0., 2.] {
            let page = straighten(ruled(w, h, degrees, [230, 130, 130]), w, h).unwrap();
            assert_eq!(page.rgba.len(), page.w * page.h * 4);
        }
    }
}

#[test]
fn leaves_pages_without_a_grid_alone() {
    for n in [3, 6, 12] {
        let page = straighten(page(n, 0), 1000, 800).unwrap();
        assert_eq!(page.angle, 0.);
    }
    assert!(straighten(vec![0; 12], 1000, 800).is_none());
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

#[test]
fn detects_sheet_under_uneven_shadow() {
    let mut img = page(3, 0);
    for y in 0..800 {
        for x in 0..1000 {
            let shade = 1.0 - 0.45 * (x as f32 / 999.) * (0.5 + 0.5 * y as f32 / 799.);
            let k = (y * 1000 + x) * 4;
            for c in 0..3 {
                img[k + c] = (f32::from(img[k + c]) * shade).round() as u8;
            }
        }
    }
    let sheet = split_sheet(&img, 1000, 800, 50, 0).unwrap();
    assert_eq!(sheet.row_count, 3);
    assert_eq!(sheet.leads.len(), 12);
    assert!(sheet.leads.iter().all(|l| l.trace.coverage > 0.98));
}

#[test]
fn deep_trough_crosses_the_row_below() {
    let mut img = page(12, 0);
    let (row, line) = (64 + 56 * 6, 64 + 56 * 7);
    for x in 470..530 {
        for y in 0..800 {
            if (row - 28..line + 28).contains(&y) {
                set(&mut img, 1000, x, y, 255);
            }
        }
    }
    let depth = |x: usize| 80. * (1. - (x as f32 - 500.).abs() / 8.).max(0.);
    for x in 470..530usize {
        let (a, b) = (depth(x), depth(x + 1));
        let y = |v: f32| (row as f32 + v).round() as usize;
        for v in y(a.min(b))..y(a.max(b)) + 2 {
            set(&mut img, 1000, x, v, 20);
            set(&mut img, 1000, x + 1, v, 20);
        }
        for v in line..line + 2 {
            set(&mut img, 1000, x, v, 20);
        }
    }
    let sheet = split_sheet(&img, 1000, 800, 50, 0).unwrap();
    let at = |lead: usize, x: usize| {
        let l = &sheet.leads[lead];
        l.trace.rows[x - l.x] + l.y as f32
    };
    let bottom = (480..520).map(|x| at(6, x)).fold(0f32, f32::max);
    assert!(
        (bottom - (row as f32 + 80.)).abs() < 4.,
        "trough at {bottom}"
    );
    for x in 480..520 {
        assert!(
            (at(7, x) - line as f32).abs() < 3.,
            "lower row left its line at {x}"
        );
    }
}

// A sustained baseline drift beyond 0.7 * step in a dense 12 x 1 layout must
// stay tracked instead of dropping into a missing-ink gap.
#[test]
fn keeps_drifting_baseline_in_dense_layout() {
    let mut img = page(12, 0);
    let row = 64 + 56 * 11;
    for x in 100..400 {
        for y in row - 28..row + 72 {
            set(&mut img, 1000, x, y, 255);
        }
    }
    let offset = |x: usize| {
        if x < 140 {
            48. * (x - 100) as f32 / 40.
        } else if x <= 360 {
            48.
        } else {
            48. * (400 - x) as f32 / 40.
        }
    };
    for x in 100..400usize {
        let (a, b) = (offset(x), offset(x + 1));
        let y = |v: f32| (row as f32 + v).round() as usize;
        for v in y(a.min(b))..y(a.max(b)) + 2 {
            set(&mut img, 1000, x, v, 20);
            set(&mut img, 1000, x + 1, v, 20);
        }
    }
    let sheet = split_sheet(&img, 1000, 800, 50, 0).unwrap();
    let v6 = &sheet.leads[11];
    assert!(
        v6.trace.coverage > 0.98,
        "drifted lead dropped into gaps: coverage={}",
        v6.trace.coverage
    );
    for x in 160..340 {
        let y = v6.trace.rows[x - v6.x] + v6.y as f32;
        assert!(
            (y - (row as f32 + 48.)).abs() < 3.,
            "drifted lead lost trace at x={x}: y={y}"
        );
    }
}

// Three adjacent rows in 12 x 1 firing tall simultaneous upward peaks (> 1.4 * step)
// at the same columns must keep their own peaks instead of cascading onto neighbors.
#[test]
fn simultaneous_tall_peaks_in_dense_layout_do_not_shift() {
    let mut img = page(12, 0);
    let rows = [64 + 56 * 8, 64 + 56 * 9, 64 + 56 * 10];
    let amps = [88.0f32, 92.0f32, 82.0f32];
    for x in 460..540 {
        for y in (rows[0] - 100)..(rows[2] + 26) {
            set(&mut img, 1000, x, y, 255);
        }
    }
    for (&row, &amp) in rows.iter().zip(&amps) {
        let height = |x: usize| amp * (1. - (x as f32 - 500.).abs() / 12.).max(0.);
        for x in 460..540usize {
            let (a, b) = (height(x), height(x + 1));
            let y = |v: f32| (row as f32 - v).round() as usize;
            for v in y(a.max(b))..y(a.min(b)) + 2 {
                set(&mut img, 1000, x, v, 20);
                set(&mut img, 1000, x + 1, v, 20);
            }
        }
    }
    let sheet = split_sheet(&img, 1000, 800, 50, 0).unwrap();
    for (idx, (&row, &amp)) in [8usize, 9, 10].into_iter().zip(rows.iter().zip(&amps)) {
        let l = &sheet.leads[idx];
        let top = (480..520)
            .map(|x| l.trace.rows[x - l.x] + l.y as f32)
            .fold(f32::MAX, f32::min);
        assert!(
            (top - (row as f32 - amp)).abs() < 6.,
            "lead {idx} peak at {top}, expected {}",
            row as f32 - amp
        );
    }
}
