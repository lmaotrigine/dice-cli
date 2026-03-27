use std::path::PathBuf;

#[must_use]
pub fn config_dir() -> Option<PathBuf> {
    let mut ptr = core::ptr::null_mut();
    let res = unsafe {
        windows_sys::Win32::UI::Shell::SHGetKnownFolderPath(
            &windows_sys::Win32::UI::Shell::FOLDERID_RoamingAppData,
            0,
            core::ptr::null_mut(),
            &raw mut ptr,
        )
    };
    #[allow(clippy::cast_sign_loss)]
    if res == 0 {
        use std::os::windows::ffi::OsStringExt;
        let len = unsafe { windows_sys::Win32::Globalization::lstrlenW(ptr) };
        let path = unsafe { core::slice::from_raw_parts(ptr, len as usize) };
        let s = std::ffi::OsString::from_wide(path);
        unsafe { windows_sys::Win32::System::Com::CoTaskMemFree(ptr as *const _) };
        Some(PathBuf::from(s))
    } else {
        unsafe { windows_sys::Win32::System::Com::CoTaskMemFree(ptr as *const _) };
        None
    }
}
