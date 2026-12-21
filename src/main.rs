use std::{
    ffi::{CString, c_char, c_void},
    sync::atomic::{AtomicI32, Ordering},
};

static COUNT: AtomicI32 = AtomicI32::new(0);

unsafe extern "C" {
    fn qt_run(setup: extern "C" fn() -> *mut c_void) -> i32;
    fn qt_window(title: *const c_char, width: i32, height: i32) -> *mut c_void;
    fn qt_label(window: *mut c_void, text: *const c_char) -> *mut c_void;
    fn qt_button(
        window: *mut c_void,
        text: *const c_char,
        clicked: extern "C" fn(*mut c_void),
        context: *mut c_void,
    );
    fn qt_set_text(label: *mut c_void, text: *const c_char);
}

extern "C" fn increment(label: *mut c_void) {
    let count = COUNT.fetch_add(1, Ordering::Relaxed).wrapping_add(1);
    if let Ok(text) = CString::new(format!("Count: {count}")) {
        // The label remains owned by the window throughout the event loop.
        unsafe { qt_set_text(label, text.as_ptr()) };
    }
}

extern "C" fn setup_window() -> *mut c_void {
    // Qt copies the strings and owns the widgets through the window.
    unsafe {
        let window = qt_window(c"Monograph Rust Qt".as_ptr(), 420, 240);
        qt_label(window, c"Rust + Qt Desktop".as_ptr());
        let count = qt_label(window, c"Count: 0".as_ptr());
        qt_button(window, c"Increment".as_ptr(), increment, count);
        window
    }
}

fn main() {
    // Qt invokes setup and click callbacks on the GUI thread.
    let exit_code = unsafe { qt_run(setup_window) };
    std::process::exit(exit_code);
}
