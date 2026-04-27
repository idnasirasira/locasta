use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use directories::BaseDirs;

use super::Journal;

const DATA_SUBDIR: &str = "locasta";
const DB_FILE: &str = "locasta.db";

fn data_dir() -> Result<PathBuf> {
    let base = BaseDirs::new().context(
        "Could not resolve your platform data directory. Set XDG_DATA_HOME or ensure a home directory exists.",
    )?;
    Ok(base.data_local_dir().join(DATA_SUBDIR))
}

pub(super) fn default_db_path() -> Result<PathBuf> {
    Ok(data_dir()?.join(DB_FILE))
}

/// Opens the journal database under the platform data directory, creating folders and schema if needed.
pub fn open_default() -> Result<Journal> {
    let path = default_db_path()?;
    ensure_parent_dir(&path)?;
    Journal::open(path)
}

fn ensure_parent_dir(path: &Path) -> Result<()> {
    if path.to_str() == Some(":memory:") {
        return Ok(());
    }
    if let Some(parent) = path.parent() {
        if parent.as_os_str().is_empty() {
            return Ok(());
        }
        fs::create_dir_all(parent).with_context(|| {
            format!(
                "Could not create data directory at {}. Check permissions.",
                parent.display()
            )
        })?;
    }
    Ok(())
}

/// Opens the journal at `db_override`, or the default platform path when `None`.
///
/// Parent directories are created for file paths (not for `:memory:`).
pub fn open_db(db_override: Option<PathBuf>) -> Result<Journal> {
    match db_override {
        None => open_default(),
        Some(path) => {
            ensure_parent_dir(&path)?;
            Journal::open(path)
        }
    }
}
