use std::path::PathBuf;

/// Return the absolute path to the bundled RPL patterns.
pub fn patterns_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("patterns")
}
