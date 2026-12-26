//! Rust cxx-qt starter - Qt-free application logic and optional Qt bindings.

pub mod app;
#[cfg(feature = "qt")]
pub mod bridge;
pub mod reactive;
pub mod utilities;

/// Force the cxx-qt and QML module initializers into a final binary.
///
/// The build scripts link `call-initializers` archives whose static constructors
/// invoke these functions, but the linker only extracts their definitions from
/// dependency rlibs when the binary itself references the symbols. Calls in
/// `main` are not enough because test harnesses replace `main`, so binaries
/// invoke this macro at crate root instead.
#[cfg(feature = "qt")]
#[macro_export]
macro_rules! init_qt {
    () => {
        unsafe extern "C" {
            fn cxx_qt_init_crate_cxx_qt() -> bool;
            fn cxx_qt_init_crate_cxx_qt_lib() -> bool;
            fn cxx_qt_init_crate_rust_cxxqt_starter() -> bool;
            fn cxx_qt_init_qml_module_com_rustcxxqt_starter() -> bool;
        }

        #[used]
        static CXX_QT_INITIALIZERS: [unsafe extern "C" fn() -> bool; 4] = [
            cxx_qt_init_crate_cxx_qt,
            cxx_qt_init_crate_cxx_qt_lib,
            cxx_qt_init_crate_rust_cxxqt_starter,
            cxx_qt_init_qml_module_com_rustcxxqt_starter,
        ];
    };
}
