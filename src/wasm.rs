//! Small, single-instance browser ABI. All returned pointers are borrowed
//! views into owned buffers. JS copies a view before the next Wasm call.
use crate::{extract, valid_dimensions, Calibration, Trace};
use std::cell::RefCell;

#[derive(Default)]
struct Buffer {
    image: Vec<u8>,
    w: usize,
    h: usize,
    trace: Option<Trace>,
    sheet: Option<crate::Sheet>,
    output: Vec<f32>,
}
thread_local! {
    static DATA: RefCell<Buffer> = RefCell::new(Buffer::default());
}

#[no_mangle]
pub extern "C" fn prepare(w: usize, h: usize) -> *mut u8 {
    DATA.with_borrow_mut(|b| {
        b.trace = None;
        b.sheet = None;
        if !valid_dimensions(w, h) {
            b.w = 0;
            b.h = 0;
            return std::ptr::null_mut();
        }
        b.w = w;
        b.h = h;
        b.image.resize(w * h * 4, 0);
        b.image.as_mut_ptr()
    })
}

/// Level the page in place. Returns the removed angle and the new size. Read
/// the pixels back through `pixels` when the angle is not zero.
#[no_mangle]
pub extern "C" fn straighten() -> *const f32 {
    DATA.with_borrow_mut(|b| {
        let image = std::mem::take(&mut b.image);
        let Some(page) = crate::straighten(image, b.w, b.h) else {
            return std::ptr::null();
        };
        b.w = page.w;
        b.h = page.h;
        b.image = page.rgba;
        b.output = vec![page.angle, page.w as f32, page.h as f32];
        b.output.as_ptr()
    })
}

#[no_mangle]
pub extern "C" fn pixels() -> *const u8 {
    DATA.with_borrow(|b| b.image.as_ptr())
}

/// Rectify a perspective-distorted quadrilateral `[TL, TR, BR, BL]` in place.
/// Returns `[new_w, new_h]` or null if the quadrilateral is invalid.
#[allow(clippy::too_many_arguments)]
#[no_mangle]
pub extern "C" fn perspective(
    x0: f32,
    y0: f32,
    x1: f32,
    y1: f32,
    x2: f32,
    y2: f32,
    x3: f32,
    y3: f32,
) -> *const f32 {
    DATA.with_borrow_mut(|b| {
        let Some(page) =
            crate::warp_perspective(&b.image, b.w, b.h, [(x0, y0), (x1, y1), (x2, y2), (x3, y3)])
        else {
            return std::ptr::null();
        };
        b.w = page.w;
        b.h = page.h;
        b.image = page.rgba;
        b.trace = None;
        b.sheet = None;
        b.output = vec![page.w as f32, page.h as f32];
        b.output.as_ptr()
    })
}

#[no_mangle]
pub extern "C" fn analyze(sensitivity: u8) -> *const f32 {
    DATA.with_borrow_mut(|b| {
        b.sheet = None;
        b.trace = extract(&b.image, b.w, b.h, sensitivity);
        let Some(t) = b.trace.as_ref() else {
            return std::ptr::null();
        };
        b.output.clear();
        b.output
            .extend([t.pitch.unwrap_or(0.), t.baseline, t.coverage]);
        b.output.extend_from_slice(&t.rows);
        b.output.as_ptr()
    })
}

/// Number of stacked traces, for pages whose arrangement was not recognized.
#[no_mangle]
pub extern "C" fn count_rows(sensitivity: u8) -> usize {
    DATA.with_borrow(|b| crate::count_rows(&b.image, b.w, b.h, sensitivity))
}

// Header: layout row count, rhythm count, pitch, total float count.
// Followed by 12 primary leads and `rhythm_rows` full-width rhythm strips.
// Each entry holds x, y, width, height, baseline, coverage, nominal row bounds,
// then one crop-relative trace position for each column of that lead.
#[no_mangle]
pub extern "C" fn analyze_sheet(sensitivity: u8, forced: usize) -> *const f32 {
    DATA.with_borrow_mut(|b| {
        b.trace = None;
        b.sheet = crate::split_sheet(&b.image, b.w, b.h, sensitivity, forced);
        let Some(sheet) = b.sheet.as_ref() else {
            return std::ptr::null();
        };
        b.output.clear();
        b.output.extend([
            sheet.row_count as f32,
            sheet.rhythm_rows as f32,
            sheet.pitch.unwrap_or(0.),
            0.,
        ]);
        for lead in sheet.leads.iter().chain(&sheet.rhythms) {
            let t = &lead.trace;
            b.output.extend([
                lead.x as f32,
                lead.y as f32,
                t.rows.len() as f32,
                lead.height as f32,
                t.baseline,
                t.coverage,
                lead.band.0 as f32,
                lead.band.1 as f32,
            ]);
            b.output.extend_from_slice(&t.rows);
        }
        b.output[3] = b.output.len() as f32;
        b.output.as_ptr()
    })
}

#[no_mangle]
pub extern "C" fn calibrate(
    pixels_per_mm: f32,
    mm_per_second: f32,
    mm_per_mv: f32,
    baseline_y: f32,
    index: usize,
) -> *const f32 {
    DATA.with_borrow_mut(|b| {
        let trace = match &b.sheet {
            Some(sheet) => sheet
                .leads
                .get(index)
                .or_else(|| sheet.rhythms.get(index.saturating_sub(sheet.leads.len())))
                .map(|l| &l.trace),
            None => b.trace.as_ref(),
        };
        let Some(t) = trace else {
            return std::ptr::null();
        };
        let scale = Calibration {
            pixels_per_mm,
            mm_per_second,
            mm_per_mv,
            baseline_y,
        };
        let Some(values) = scale.samples(&t.rows) else {
            return std::ptr::null();
        };
        b.output = values;
        b.output.as_ptr()
    })
}
