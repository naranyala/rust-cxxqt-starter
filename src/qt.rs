//! A small GUI-thread-only API for the Qt Widgets bridge.
//!
//! Run the application on the main thread. Widgets belong to their window and
//! remain valid until `run` returns. Using a handle afterward is rejected.
mod ffi;

use std::{
    cell::RefCell,
    collections::HashMap,
    ffi::{CStr, CString, c_char},
    marker::PhantomData,
    panic::{AssertUnwindSafe, catch_unwind},
    ptr::NonNull,
    rc::Rc,
};

type Callback = Rc<dyn Fn(i32, String)>;
type Setup = Box<dyn FnOnce() -> Window>;

#[derive(Default)]
struct Runtime {
    generation: u64,
    running: bool,
    setup: Option<Setup>,
    callbacks: HashMap<i32, Callback>,
    validators: HashMap<i32, Rc<dyn Fn() -> bool>>,
    next_id: i32,
}

thread_local! {
    static RUNTIME: RefCell<Runtime> = RefCell::new(Runtime::default());
}

fn string(value: &str) -> CString {
    CString::new(value.replace('\0', "�")).expect("NUL characters were replaced")
}

#[derive(Clone, Copy)]
struct Raw {
    ptr: NonNull<std::ffi::c_void>,
    generation: u64,
    // Qt widgets must stay on the GUI thread.
    _thread: PhantomData<Rc<()>>,
}

impl Raw {
    fn new(ptr: ffi::Handle) -> Self {
        let generation = RUNTIME.with(|runtime| {
            let runtime = runtime.borrow();
            assert!(runtime.running, "Qt application is not running");
            runtime.generation
        });
        Self {
            ptr: NonNull::new(ptr).expect("Qt returned a null widget"),
            generation,
            _thread: PhantomData,
        }
    }

    fn get(self) -> ffi::Handle {
        RUNTIME.with(|runtime| {
            let runtime = runtime.borrow();
            assert!(
                runtime.running && runtime.generation == self.generation,
                "Qt widget has expired"
            );
        });
        self.ptr.as_ptr()
    }
}

fn register(callback: impl Fn(i32, String) + 'static) -> i32 {
    RUNTIME.with(|runtime| {
        let mut runtime = runtime.borrow_mut();
        assert!(runtime.running, "Qt application is not running");
        runtime.next_id = runtime
            .next_id
            .checked_add(1)
            .expect("Too many Qt callbacks");
        let id = runtime.next_id;
        runtime.callbacks.insert(id, Rc::new(callback));
        id
    })
}

fn register_validator(callback: impl Fn() -> bool + 'static) -> i32 {
    RUNTIME.with(|runtime| {
        let mut runtime = runtime.borrow_mut();
        assert!(runtime.running, "Qt application is not running");
        runtime.next_id = runtime
            .next_id
            .checked_add(1)
            .expect("Too many Qt callbacks");
        let id = runtime.next_id;
        runtime.validators.insert(id, Rc::new(callback));
        id
    })
}

extern "C" fn validate(id: i32) -> i32 {
    let callback = RUNTIME.with(|runtime| runtime.borrow().validators.get(&id).cloned());
    match callback {
        Some(callback) => match catch_unwind(AssertUnwindSafe(|| callback())) {
            Ok(valid) => i32::from(valid),
            Err(_) => {
                log::error!("A Qt wizard validator panicked");
                0
            }
        },
        None => 0,
    }
}

extern "C" fn dispatch(id: i32, row: i32, text: *const c_char) {
    let callback = RUNTIME.with(|runtime| runtime.borrow().callbacks.get(&id).cloned());
    if let Some(callback) = callback {
        // The bridge keeps the UTF-8 string alive for this call.
        let text = if text.is_null() {
            String::new()
        } else {
            unsafe { CStr::from_ptr(text) }
                .to_string_lossy()
                .into_owned()
        };
        if catch_unwind(AssertUnwindSafe(|| callback(row, text))).is_err() {
            log::error!("A Qt event callback panicked");
        }
    }
}

extern "C" fn setup() -> ffi::Handle {
    let setup = RUNTIME.with(|runtime| runtime.borrow_mut().setup.take());
    match catch_unwind(AssertUnwindSafe(|| {
        setup.expect("Missing Qt setup")().0.get()
    })) {
        Ok(window) => window,
        Err(_) => {
            log::error!("Qt application setup panicked");
            std::ptr::null_mut()
        }
    }
}

/// Start the Qt event loop. The setup closure builds the window on the GUI thread.
pub fn run(title: &str, width: i32, height: i32, build: impl FnOnce(Window) + 'static) -> i32 {
    let title = title.to_owned();
    RUNTIME.with(|runtime| {
        let mut runtime = runtime.borrow_mut();
        assert!(!runtime.running, "Qt application is already running");
        runtime.generation = runtime
            .generation
            .checked_add(1)
            .expect("Qt session limit reached");
        runtime.running = true;
        runtime.next_id = 0;
        runtime.setup = Some(Box::new(move || {
            let window = Window(Raw::new(unsafe {
                ffi::qt_window(string(&title).as_ptr(), width, height)
            }));
            build(window);
            window
        }));
    });
    let result = unsafe { ffi::qt_run(setup) };
    RUNTIME.with(|runtime| {
        let mut runtime = runtime.borrow_mut();
        runtime.running = false;
        runtime.setup = None;
        runtime.callbacks.clear();
        runtime.validators.clear();
    });
    result
}

#[derive(Clone, Copy)]
pub struct Window(Raw);
#[derive(Clone, Copy)]
pub struct Container(Raw);
#[derive(Clone, Copy)]
pub struct Label(Raw);
#[derive(Clone, Copy)]
pub struct Button(Raw);
#[derive(Clone, Copy)]
pub struct Input(Raw);
#[derive(Clone, Copy)]
pub struct List {
    raw: Raw,
    checkable: bool,
}
#[derive(Clone, Copy)]
pub struct Calendar {
    raw: Raw,
    callback: i32,
}
#[derive(Clone, Copy)]
pub struct Accordion(Raw);
#[derive(Clone, Copy)]
pub struct Dialog(Raw);
#[derive(Clone, Copy)]
pub struct Wizard(Raw);

#[derive(Clone, Copy)]
pub enum LabelRole {
    Normal,
    Heading,
    Muted,
    Value,
}

impl LabelRole {
    fn name(self) -> &'static str {
        match self {
            Self::Normal => "normal",
            Self::Heading => "heading",
            Self::Muted => "muted",
            Self::Value => "value",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ListMode {
    Plain,
    Checkable,
}

#[derive(Debug, PartialEq, Eq)]
pub struct ListEvent {
    pub row: usize,
    /// Present for checkbox changes, absent for activation of a plain item.
    pub checked: Option<bool>,
}

macro_rules! widget_methods {
    ($type:ty, $raw:expr) => {
        impl $type {
            pub fn focus(self) {
                unsafe { ffi::qt_focus(($raw)(self).get()) }
            }
            pub fn set_enabled(self, enabled: bool) {
                unsafe { ffi::qt_set_enabled(($raw)(self).get(), i32::from(enabled)) }
            }
            pub fn set_tooltip(self, text: &str) {
                unsafe { ffi::qt_tooltip(($raw)(self).get(), string(text).as_ptr()) }
            }
        }
    };
}

widget_methods!(Window, |w: Window| w.0);
widget_methods!(Container, |w: Container| w.0);
widget_methods!(Label, |w: Label| w.0);
widget_methods!(Button, |w: Button| w.0);
widget_methods!(Input, |w: Input| w.0);
widget_methods!(List, |w: List| w.raw);
widget_methods!(Calendar, |w: Calendar| w.raw);
widget_methods!(Accordion, |w: Accordion| w.0);
widget_methods!(Dialog, |w: Dialog| w.0);
widget_methods!(Wizard, |w: Wizard| w.0);

impl Window {
    pub fn page(self) -> Container {
        Container(Raw::new(unsafe { ffi::qt_page(self.0.get()) }))
    }

    pub fn show(self, page: Container) {
        unsafe { ffi::qt_show_page(self.0.get(), page.0.get()) }
    }

    /// Create a reusable modal dialog owned by this window.
    pub fn dialog(self, title: &str, width: i32, height: i32) -> Dialog {
        Dialog(Raw::new(unsafe {
            ffi::qt_dialog(self.0.get(), string(title).as_ptr(), width, height)
        }))
    }

    pub fn wizard(self, title: &str) -> Wizard {
        Wizard(Raw::new(unsafe {
            ffi::qt_wizard(self.0.get(), string(title).as_ptr())
        }))
    }
}

impl Container {
    /// Add collapsible sections. Exclusive accordions keep at most one section open.
    pub fn accordion(self, exclusive: bool) -> Accordion {
        Accordion(Raw::new(unsafe {
            ffi::qt_accordion(self.0.get(), i32::from(exclusive))
        }))
    }

    /// Add a horizontal group for controls.
    pub fn row(self) -> Self {
        Self(Raw::new(unsafe { ffi::qt_row(self.0.get()) }))
    }

    /// Add flexible space to a vertical page.
    pub fn stretch(self) {
        unsafe { ffi::qt_stretch(self.0.get()) }
    }

    pub fn label(self, text: &str, role: LabelRole) -> Label {
        Label(Raw::new(unsafe {
            ffi::qt_label(
                self.0.get(),
                string(text).as_ptr(),
                string(role.name()).as_ptr(),
            )
        }))
    }

    pub fn button(self, text: &str, clicked: impl Fn() + 'static) -> Button {
        let id = register(move |_, _| clicked());
        let ptr = unsafe { ffi::qt_button(self.0.get(), string(text).as_ptr(), id, dispatch) };
        // The bridge returns the button widget.
        Button(Raw::new(ptr))
    }

    pub fn input(
        self,
        placeholder: &str,
        changed: impl Fn(String) + 'static,
        submitted: impl Fn() + 'static,
    ) -> Input {
        let change = register(move |_, text| changed(text));
        let submit = register(move |_, _| submitted());
        Input(Raw::new(unsafe {
            ffi::qt_edit(
                self.0.get(),
                string(placeholder).as_ptr(),
                change,
                submit,
                dispatch,
            )
        }))
    }

    pub fn list(self, mode: ListMode, event: impl Fn(ListEvent) + 'static) -> List {
        let checkable = mode == ListMode::Checkable;
        let id = register(move |row, text| {
            if let Ok(row) = usize::try_from(row) {
                event(ListEvent {
                    row,
                    checked: checkable.then_some(text == "1"),
                });
            }
        });
        let ptr = unsafe { ffi::qt_list(self.0.get(), i32::from(checkable), id, dispatch) };
        List {
            raw: Raw::new(ptr),
            checkable,
        }
    }

    pub fn calendar(self, date: &str, changed: impl Fn(String) + 'static) -> Calendar {
        let id = register(move |_, date| changed(date));
        let ptr = unsafe { ffi::qt_calendar(self.0.get(), string(date).as_ptr(), id, dispatch) };
        Calendar {
            raw: Raw::new(ptr),
            callback: id,
        }
    }

    pub fn on_escape(self, callback: impl Fn() + 'static) {
        let id = register(move |_, _| callback());
        unsafe { ffi::qt_escape(self.0.get(), id, dispatch) }
    }
}

impl Accordion {
    /// Add a section and return its content container.
    pub fn section(self, title: &str, expanded: bool) -> Container {
        Container(Raw::new(unsafe {
            ffi::qt_accordion_section(self.0.get(), string(title).as_ptr(), i32::from(expanded))
        }))
    }
}

impl Dialog {
    pub fn body(self) -> Container {
        Container(self.0)
    }
    /// Run modally. Returns true when accepted.
    pub fn exec(self) -> bool {
        unsafe { ffi::qt_dialog_exec(self.0.get()) != 0 }
    }
    pub fn accept(self) {
        unsafe { ffi::qt_dialog_finish(self.0.get(), 1) }
    }
    pub fn reject(self) {
        unsafe { ffi::qt_dialog_finish(self.0.get(), 0) }
    }
}

impl Wizard {
    /// Add a step. Its validator runs before advancing or finishing.
    pub fn page(
        self,
        title: &str,
        subtitle: &str,
        valid: impl Fn() -> bool + 'static,
    ) -> Container {
        let id = register_validator(valid);
        Container(Raw::new(unsafe {
            ffi::qt_wizard_page(
                self.0.get(),
                string(title).as_ptr(),
                string(subtitle).as_ptr(),
                id,
                validate,
            )
        }))
    }

    /// Run modally. Returns true when the wizard finishes.
    pub fn exec(self) -> bool {
        unsafe { ffi::qt_wizard_exec(self.0.get()) != 0 }
    }
}

impl Label {
    pub fn set_text(self, text: &str) {
        unsafe { ffi::qt_set_text(self.0.get(), string(text).as_ptr()) }
    }
}

impl Input {
    /// Clear without emitting a change callback.
    pub fn clear(self) {
        unsafe { ffi::qt_edit_clear(self.0.get()) }
    }
}

impl List {
    pub fn clear(self) {
        unsafe { ffi::qt_list_clear(self.raw.get()) }
    }
    pub fn add(self, text: &str, checked: bool) {
        let value = if self.checkable {
            i32::from(checked)
        } else {
            -1
        };
        unsafe { ffi::qt_list_add(self.raw.get(), string(text).as_ptr(), value) }
    }
    pub fn selected(self) -> Option<usize> {
        usize::try_from(unsafe { ffi::qt_list_row(self.raw.get()) }).ok()
    }
    pub fn select_first(self) {
        unsafe { ffi::qt_list_select_first(self.raw.get()) }
    }
}

impl Calendar {
    /// Notify the change handler of the current selection.
    pub fn notify(self) {
        unsafe { ffi::qt_calendar_notify(self.raw.get(), self.callback, dispatch) }
    }
    /// Select an ISO date. Returns false for an invalid date.
    pub fn set_date(self, date: &str) -> bool {
        unsafe { ffi::qt_calendar_set_date(self.raw.get(), string(date).as_ptr()) != 0 }
    }
}
