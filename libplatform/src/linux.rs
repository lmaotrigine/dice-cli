use std::{ffi::OsString, path::PathBuf};

fn is_absolute(p: OsString) -> Option<PathBuf> {
    let path = PathBuf::from(p);
    path.is_absolute().then_some(path)
}

#[must_use]
pub fn config_dir() -> Option<PathBuf> {
    crate::home().map(|h| {
        std::env::var_os("XDG_CONFIG_HOME").and_then(is_absolute).unwrap_or_else(|| h.join(".config")).join("dice")
    })
}
