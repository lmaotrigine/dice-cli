use std::path::PathBuf;

#[must_use]
pub fn config_dir() -> Option<PathBuf> {
    crate::home().map(|h| h.join("Library/Application Support/lmaotrigine.dice"))
}
