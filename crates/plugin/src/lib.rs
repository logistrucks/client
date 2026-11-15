//! Logistrucks telemetry plugin for Euro Truck Simulator 2.
//!
//! The game loads this library from its `plugins` folder and calls the two
//! exported entry points below. For now they only negotiate the API version;
//! the three worker threads described in ADR 0002 come with increment 1.
//!
//! Golden rule: nothing that happens here may crash the game. Every entry point
//! catches panics before they reach the FFI boundary, and the plugin never
//! writes to the standard streams, which belong to the game.
#![deny(clippy::print_stdout, clippy::print_stderr)]

use core::ffi::c_void;
use std::panic::{self, AssertUnwindSafe};

use logistrucks_sdk_sys::{
    SCS_RESULT_GENERIC_ERROR, SCS_RESULT_OK, SCS_RESULT_UNSUPPORTED, scs_result_t, scs_u32_t,
    version_major,
};

/// Major telemetry API version this plugin understands.
const SUPPORTED_MAJOR: u16 = 1;

/// Called by the game when it loads the plugin.
///
/// `params` points to a `scs_telemetry_init_params_t` structure whose layout
/// depends on the game; it is not read yet.
#[unsafe(no_mangle)]
pub extern "C" fn scs_telemetry_init(version: scs_u32_t, params: *const c_void) -> scs_result_t {
    guard(|| init(version, params))
}

/// Called by the game before it unloads the plugin.
#[unsafe(no_mangle)]
pub extern "C" fn scs_telemetry_shutdown() {
    guard(|| ());
}

fn init(version: scs_u32_t, params: *const c_void) -> scs_result_t {
    if params.is_null() || version_major(version) != SUPPORTED_MAJOR {
        return SCS_RESULT_UNSUPPORTED;
    }
    SCS_RESULT_OK
}

/// Runs `f` and turns a panic into a fallback value instead of unwinding into
/// the game.
fn guard<T: Fallback>(f: impl FnOnce() -> T) -> T {
    panic::catch_unwind(AssertUnwindSafe(f)).unwrap_or_else(|_| T::fallback())
}

/// Value returned to the game when a panic was caught.
trait Fallback {
    fn fallback() -> Self;
}

impl Fallback for scs_result_t {
    fn fallback() -> Self {
        SCS_RESULT_GENERIC_ERROR
    }
}

impl Fallback for () {
    fn fallback() -> Self {}
}

#[cfg(test)]
mod tests {
    use super::*;
    use logistrucks_sdk_sys::{SCS_TELEMETRY_VERSION_1_01, make_version};

    fn dummy_params() -> *const c_void {
        core::ptr::NonNull::<c_void>::dangling().as_ptr()
    }

    #[test]
    fn accepts_version_1() {
        assert_eq!(
            scs_telemetry_init(SCS_TELEMETRY_VERSION_1_01, dummy_params()),
            SCS_RESULT_OK
        );
    }

    #[test]
    fn rejects_unknown_major_version() {
        assert_eq!(
            scs_telemetry_init(make_version(2, 0), dummy_params()),
            SCS_RESULT_UNSUPPORTED
        );
    }

    #[test]
    fn rejects_null_params() {
        assert_eq!(
            scs_telemetry_init(SCS_TELEMETRY_VERSION_1_01, core::ptr::null()),
            SCS_RESULT_UNSUPPORTED
        );
    }

    #[test]
    fn panics_never_cross_the_ffi_boundary() {
        let previous_hook = panic::take_hook();
        panic::set_hook(Box::new(|_| {}));
        let result: scs_result_t = guard(|| panic!("boom"));
        panic::set_hook(previous_hook);
        assert_eq!(result, SCS_RESULT_GENERIC_ERROR);
    }
}
