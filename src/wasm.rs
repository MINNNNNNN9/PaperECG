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
    output: Vec<f32>,
}
thread_local! {
    static DATA: RefCell<Buffer> = RefCell::new(Buffer::default());
}

#[no_mangle]
pub extern "C" fn prepare(w: usize, h: usize) -> *mut u8 {
    DATA.with_borrow_mut(|b| {
        b.trace = None;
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

#[no_mangle]
pub extern "C" fn analyze(sensitivity: u8) -> *const f32 {
    DATA.with_borrow_mut(|b| {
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

#[no_mangle]
pub extern "C" fn calibrate(
    pixels_per_mm: f32,
    mm_per_second: f32,
    mm_per_mv: f32,
    baseline_y: f32,
) -> *const f32 {
    DATA.with_borrow_mut(|b| {
        let Some(t) = b.trace.as_ref() else {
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
