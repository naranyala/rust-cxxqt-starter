use cxx_qt_lib::QString;
use std::pin::Pin;

#[cxx_qt::bridge]
mod ffi {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
    }

    extern "RustQt" {
        #[qobject]
        #[namespace = "monograph"]
        type EventBridge = super::EventBridgeRust;

        #[qinvokable]
        #[cxx_name = "dispatchEvent"]
        fn dispatch_event(self: Pin<&mut EventBridge>, id: i32, row: i32, text: &QString);

        #[qinvokable]
        #[cxx_name = "validateEvent"]
        fn validate_event(&self, id: i32) -> bool;
    }
}

#[derive(Default)]
pub struct EventBridgeRust;

impl ffi::EventBridge {
    pub fn dispatch_event(self: Pin<&mut Self>, id: i32, row: i32, text: &QString) {
        super::dispatch(id, row, text.to_string());
    }

    pub fn validate_event(&self, id: i32) -> bool {
        super::validate(id)
    }
}
