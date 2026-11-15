//! Types and constants of the SCS Telemetry SDK C ABI.
//!
//! Only the handful of definitions the plugin entry points need live here for
//! now. They are written by hand and **must be checked against the SDK headers**
//! (`scssdk.h`, `scssdk_telemetry.h`) during spike S3. Once S3 tells us whether
//! the headers may be redistributed, the rest of the ABI will be generated with
//! bindgen from a local copy of the SDK.
#![no_std]
#![allow(non_camel_case_types)]

/// `scs_u32_t`.
pub type scs_u32_t = u32;

/// `scs_result_t`: every SDK call returns one of the `SCS_RESULT_*` codes.
pub type scs_result_t = i32;

/// The call succeeded.
pub const SCS_RESULT_OK: scs_result_t = 0;
/// The requested API version is not supported.
pub const SCS_RESULT_UNSUPPORTED: scs_result_t = -1;
/// An argument was invalid.
pub const SCS_RESULT_INVALID_PARAMETER: scs_result_t = -2;
/// The callback or channel is already registered.
pub const SCS_RESULT_ALREADY_REGISTERED: scs_result_t = -3;
/// The requested item does not exist.
pub const SCS_RESULT_NOT_FOUND: scs_result_t = -4;
/// The value type is not supported.
pub const SCS_RESULT_UNSUPPORTED_TYPE: scs_result_t = -5;
/// The operation is not allowed at this time.
pub const SCS_RESULT_NOT_NOW: scs_result_t = -6;
/// Any other failure.
pub const SCS_RESULT_GENERIC_ERROR: scs_result_t = -7;

/// Equivalent of the `SCS_MAKE_VERSION(major, minor)` macro.
#[must_use]
pub const fn make_version(major: u16, minor: u16) -> scs_u32_t {
    ((major as u32) << 16) | minor as u32
}

/// Major part of a packed SDK version.
#[must_use]
pub const fn version_major(version: scs_u32_t) -> u16 {
    (version >> 16) as u16
}

/// Minor part of a packed SDK version.
#[must_use]
pub const fn version_minor(version: scs_u32_t) -> u16 {
    (version & 0xffff) as u16
}

/// Telemetry API version 1.01, the one the plugin is written against.
pub const SCS_TELEMETRY_VERSION_1_01: scs_u32_t = make_version(1, 1);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_round_trip() {
        let version = make_version(1, 18);
        assert_eq!(version_major(version), 1);
        assert_eq!(version_minor(version), 18);
        assert_eq!(SCS_TELEMETRY_VERSION_1_01, 0x0001_0001);
    }
}
