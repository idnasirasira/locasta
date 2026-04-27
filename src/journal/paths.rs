use std::fs;
use std::path::PathBuf;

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
    let parent = path.parent().ok_or_else(|| {
        anyhow::anyhow!("Invalid database path: {}.", path.display())
    })?;
    fs::create_dir_all(parent).with_context(|| {
        format!(
            "Could not create data directory at {}. Check permissions.",
            parent.display()
        )
    })?;
    Journal::open(path)
}
