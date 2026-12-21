use std::ffi::{c_char, c_void};

pub(super) type Handle = *mut c_void;
pub(super) type Event = extern "C" fn(i32, i32, *const c_char);
pub(super) type Validate = extern "C" fn(i32) -> i32;

unsafe extern "C" {
    pub(super) fn qt_run(setup: extern "C" fn() -> Handle) -> i32;
    pub(super) fn qt_window(title: *const c_char, width: i32, height: i32) -> Handle;
    pub(super) fn qt_page(window: Handle) -> Handle;
    pub(super) fn qt_show_page(window: Handle, page: Handle);
    pub(super) fn qt_label(page: Handle, text: *const c_char, role: *const c_char) -> Handle;
    pub(super) fn qt_set_text(label: Handle, text: *const c_char);
    pub(super) fn qt_button(page: Handle, text: *const c_char, action: i32, event: Event)
    -> Handle;
    pub(super) fn qt_row(page: Handle) -> Handle;
    pub(super) fn qt_stretch(page: Handle);
    pub(super) fn qt_edit(
        page: Handle,
        placeholder: *const c_char,
        change: i32,
        submit: i32,
        event: Event,
    ) -> Handle;
    pub(super) fn qt_edit_clear(edit: Handle);
    pub(super) fn qt_list(page: Handle, checkable: i32, action: i32, event: Event) -> Handle;
    pub(super) fn qt_list_clear(list: Handle);
    pub(super) fn qt_list_add(list: Handle, text: *const c_char, checked: i32);
    pub(super) fn qt_list_row(list: Handle) -> i32;
    pub(super) fn qt_list_select_first(list: Handle);
    pub(super) fn qt_focus(widget: Handle);
    pub(super) fn qt_set_enabled(widget: Handle, enabled: i32);
    pub(super) fn qt_tooltip(widget: Handle, text: *const c_char);
    pub(super) fn qt_escape(page: Handle, action: i32, event: Event);
    pub(super) fn qt_calendar(
        page: Handle,
        date: *const c_char,
        action: i32,
        event: Event,
    ) -> Handle;
    pub(super) fn qt_calendar_notify(calendar: Handle, action: i32, event: Event);
    pub(super) fn qt_calendar_set_date(calendar: Handle, date: *const c_char) -> i32;
    pub(super) fn qt_accordion(parent: Handle, exclusive: i32) -> Handle;
    pub(super) fn qt_accordion_section(
        accordion: Handle,
        title: *const c_char,
        expanded: i32,
    ) -> Handle;
    pub(super) fn qt_dialog(
        window: Handle,
        title: *const c_char,
        width: i32,
        height: i32,
    ) -> Handle;
    pub(super) fn qt_dialog_exec(dialog: Handle) -> i32;
    pub(super) fn qt_dialog_finish(dialog: Handle, accept: i32);
    pub(super) fn qt_wizard(window: Handle, title: *const c_char) -> Handle;
    pub(super) fn qt_wizard_page(
        wizard: Handle,
        title: *const c_char,
        subtitle: *const c_char,
        validator: i32,
        validate: Validate,
    ) -> Handle;
    pub(super) fn qt_wizard_exec(wizard: Handle) -> i32;
}
