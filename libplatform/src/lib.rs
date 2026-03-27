#![forbid(
    dead_code,
    deprecated,
    future_incompatible,
    missing_copy_implementations,
    missing_debug_implementations,
    nonstandard_style,
    rust_2018_idioms,
    trivial_casts,
    trivial_numeric_casts,
    unused,
    clippy::std_instead_of_core,
    clippy::todo,
    clippy::unimplemented
)]
#![deny(
    clippy::all,
    clippy::pedantic,
    clippy::nursery,
    clippy::cargo,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic
)]

#[cfg(unix)]
use std::{ffi::OsString, path::PathBuf};

#[cfg_attr(not(any(target_os = "macos", target_os = "ios", target_os = "windows")), path = "linux.rs")]
#[cfg_attr(any(target_os = "macos", target_os = "ios"), path = "mac.rs")]
#[cfg_attr(target_os = "windows", path = "windows.rs")]
mod sys;

#[cfg(unix)]
fn home() -> Option<PathBuf> {
    fn fallback() -> Option<OsString> {
        #[cfg(any(target_os = "android", target_os = "ios", target_os = "emscripten"))]
        return None;
        #[cfg(not(any(target_os = "android", target_os = "ios", target_os = "emscripten")))]
        {
            #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
            let size = match unsafe { libc::sysconf(libc::_SC_GETPW_R_SIZE_MAX) } {
                n if n < 0 => 512usize,
                n => n as usize,
            };
            let mut buf = Vec::with_capacity(size);
            let mut passwd = unsafe { core::mem::zeroed() };
            let mut res = core::ptr::null_mut();
            match unsafe {
                libc::getpwuid_r(libc::getuid(), &raw mut passwd, buf.as_mut_ptr(), buf.capacity(), &raw mut res)
            } {
                0 if !res.is_null() => {
                    use std::os::unix::ffi::OsStringExt;

                    let ptr = passwd.pw_dir.cast_const();
                    let bytes = unsafe { core::ffi::CStr::from_ptr(ptr).to_bytes() };
                    (!bytes.is_empty()).then(|| OsString::from_vec(bytes.to_vec()))
                }
                _ => None,
            }
        }
    }
    std::env::var_os("HOME").and_then(|h| (!h.is_empty()).then_some(h)).or_else(fallback).map(PathBuf::from)
}

pub use sys::config_dir;
