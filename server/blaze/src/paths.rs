//! Where the server keeps its own files: the club, the settings and the
//! special-card list in `data`, the logs in `logs`, both under
//! `%APPDATA%\FUT13Enhanced` (`FUT13ENHANCED_HOME` names another folder).
//! Nothing is written into the game's folder.

use std::path::PathBuf;
use std::sync::LazyLock;

static HOME: LazyLock<PathBuf> = LazyLock::new(|| {
    std::env::var_os("FUT13ENHANCED_HOME").map(PathBuf::from).unwrap_or_else(|| {
        PathBuf::from(std::env::var_os("APPDATA").unwrap_or_default()).join("FUT13Enhanced")
    })
});

pub fn data_dir() -> PathBuf {
    HOME.join("data")
}

/// A file in the data folder.
pub fn data(name: &str) -> PathBuf {
    data_dir().join(name)
}

pub fn logs() -> PathBuf {
    HOME.join("logs")
}
