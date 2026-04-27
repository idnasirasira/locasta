//! Journal feature: [`Entry`] records and SQLite-backed [`Journal`] persistence.

mod entry;
mod paths;

pub use entry::{Activity, Entry, Location};
pub use paths::{open_db, open_default};

use std::path::Path;

use anyhow::{bail, Context, Result};
use chrono::{DateTime, Local};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

const CREATE_ENTRIES_SQL: &str = "
CREATE TABLE IF NOT EXISTS entries (
    id TEXT PRIMARY KEY NOT NULL,
    timestamp_rfc3339 TEXT NOT NULL,
    location TEXT NOT NULL,
    activity TEXT NOT NULL,
    notes TEXT
);
";

/// SQLite-backed journal using a single connection (appropriate for this CLI).
pub struct Journal {
    conn: Connection,
}

#[derive(Debug, Deserialize)]
struct ImportRow {
    id: String,
    timestamp: String,
    location: String,
    activity: String,
    notes: Option<String>,
}

impl Journal {
    /// Opens or creates the database at `db_path` and ensures the `entries` table exists.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use locasta::journal::Journal;
    ///
    /// # fn main() -> anyhow::Result<()> {
    /// let journal = Journal::open(std::env::temp_dir().join("demo.db"))?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn open(db_path: impl AsRef<Path>) -> Result<Self> {
        let db_path = db_path.as_ref();
        let conn = Connection::open(db_path).with_context(|| {
            format!(
                "Could not open database at {}. Check file permissions.",
                db_path.display()
            )
        })?;
        conn.execute_batch(CREATE_ENTRIES_SQL).with_context(|| {
            format!(
                "Could not initialize database schema at {}.",
                db_path.display()
            )
        })?;
        Ok(Self { conn })
    }

    /// Inserts a new row and returns the stored [`Entry`].
    ///
    /// # Examples
    ///
    /// ```
    /// use locasta::journal::{Activity, Journal, Location};
    ///
    /// # fn main() -> anyhow::Result<()> {
    /// let mut journal = Journal::open(":memory:")?;
    /// let entry = journal.add(
    ///     Activity::new("Walk"),
    ///     Location::new("Park"),
    ///     None,
    /// )?;
    /// assert!(!entry.short_id().is_empty());
    /// # Ok(())
    /// # }
    /// ```
    pub fn add(
        &mut self,
        activity: Activity,
        location: Location,
        notes: Option<String>,
    ) -> Result<Entry> {
        // CLI order is activity-then-location; [`Entry::new`] takes location-then-activity.
        let entry = Entry::new(location, activity, notes);
        let ts = entry.timestamp.to_rfc3339();
        let rows = self
            .conn
            .execute(
                "INSERT INTO entries (id, timestamp_rfc3339, location, activity, notes) VALUES (?1, ?2, ?3, ?4, ?5)",
                params![
                    entry.id.to_string(),
                    ts,
                    entry.location.as_ref(),
                    entry.activity.as_ref(),
                    entry.notes,
                ],
            )
            .context("Failed to insert a new journal entry.")?;
        if rows != 1 {
            bail!("Insert did not affect exactly one row (got {}).", rows);
        }
        Ok(entry)
    }

    /// Imports entries from an `export`-compatible JSON array.
    ///
    /// When `replace` is true, existing rows are deleted first.
    /// Returns number of imported rows.
    pub fn import_json(&mut self, json: &str, replace: bool) -> Result<usize> {
        let rows: Vec<ImportRow> =
            serde_json::from_str(json).context("Import JSON must be an array of entries.")?;

        let tx = self
            .conn
            .transaction()
            .context("Failed to start import transaction.")?;
        if replace {
            tx.execute("DELETE FROM entries", [])
                .context("Failed to clear entries before replace import.")?;
        }

        let mut imported = 0usize;
        for row in rows {
            let id = Uuid::parse_str(&row.id)
                .with_context(|| format!("Invalid import id {:?}.", row.id))?
                .to_string();
            let ts = DateTime::parse_from_rfc3339(&row.timestamp)
                .with_context(|| format!("Invalid import timestamp {:?}.", row.timestamp))?
                .to_rfc3339();
            if row.location.trim().is_empty() {
                bail!("Import row with id {} has empty location.", id);
            }
            if row.activity.trim().is_empty() {
                bail!("Import row with id {} has empty activity.", id);
            }

            tx.execute(
                "INSERT OR REPLACE INTO entries (id, timestamp_rfc3339, location, activity, notes) VALUES (?1, ?2, ?3, ?4, ?5)",
                params![id, ts, row.location, row.activity, row.notes],
            )
            .context("Failed to write imported entry.")?;
            imported += 1;
        }

        tx.commit()
            .context("Failed to commit import transaction.")?;
        Ok(imported)
    }

    /// Lists entries newest-first, optionally capped at `limit` rows.
    ///
    /// # Examples
    ///
    /// ```
    /// use locasta::journal::Journal;
    ///
    /// # fn main() -> anyhow::Result<()> {
    /// let journal = Journal::open(":memory:")?;
    /// let recent = journal.list_slice(Some(5))?;
    /// # let _: Vec<locasta::journal::Entry> = recent;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list_slice(&self, limit: Option<usize>) -> Result<Vec<Entry>> {
        match limit {
            Some(lim) => {
                let mut out = Vec::with_capacity(lim);
                let mut stmt = self
                    .conn
                    .prepare(
                        "SELECT id, timestamp_rfc3339, location, activity, notes \
                         FROM entries \
                         ORDER BY timestamp_rfc3339 DESC \
                         LIMIT ?1",
                    )
                    .context("Failed to prepare list query.")?;
                let iter = stmt
                    .query_map(params![lim as i64], map_row)
                    .context("Failed to run list query.")?;
                for row in iter {
                    out.push(row.context("Failed to read a row while listing entries.")?);
                }
                Ok(out)
            }
            None => {
                let mut out = Vec::new();
                let mut stmt = self
                    .conn
                    .prepare(
                        "SELECT id, timestamp_rfc3339, location, activity, notes \
                         FROM entries \
                         ORDER BY timestamp_rfc3339 DESC",
                    )
                    .context("Failed to prepare list query.")?;
                let iter = stmt
                    .query_map([], map_row)
                    .context("Failed to run list query.")?;
                for row in iter {
                    out.push(row.context("Failed to read a row while listing entries.")?);
                }
                Ok(out)
            }
        }
    }

    /// Lists entries newest-first within `[since, until]` (RFC3339 strings), optionally capped.
    pub fn list_between(
        &self,
        since_rfc3339: Option<&str>,
        until_rfc3339: Option<&str>,
        limit: Option<usize>,
    ) -> Result<Vec<Entry>> {
        let mut out = match limit {
            Some(lim) => Vec::with_capacity(lim),
            None => Vec::new(),
        };

        match (since_rfc3339, until_rfc3339, limit) {
            (Some(since), Some(until), Some(lim)) => {
                let mut stmt = self
                    .conn
                    .prepare(
                        "SELECT id, timestamp_rfc3339, location, activity, notes \
                         FROM entries \
                         WHERE timestamp_rfc3339 >= ?1 AND timestamp_rfc3339 <= ?2 \
                         ORDER BY timestamp_rfc3339 DESC \
                         LIMIT ?3",
                    )
                    .context("Failed to prepare range list query.")?;
                let iter = stmt
                    .query_map(params![since, until, lim as i64], map_row)
                    .context("Failed to run range list query.")?;
                for row in iter {
                    out.push(row.context("Failed to read a row while listing range entries.")?);
                }
            }
            (Some(since), Some(until), None) => {
                let mut stmt = self
                    .conn
                    .prepare(
                        "SELECT id, timestamp_rfc3339, location, activity, notes \
                         FROM entries \
                         WHERE timestamp_rfc3339 >= ?1 AND timestamp_rfc3339 <= ?2 \
                         ORDER BY timestamp_rfc3339 DESC",
                    )
                    .context("Failed to prepare range list query.")?;
                let iter = stmt
                    .query_map(params![since, until], map_row)
                    .context("Failed to run range list query.")?;
                for row in iter {
                    out.push(row.context("Failed to read a row while listing range entries.")?);
                }
            }
            (Some(since), None, Some(lim)) => {
                let mut stmt = self
                    .conn
                    .prepare(
                        "SELECT id, timestamp_rfc3339, location, activity, notes \
                         FROM entries \
                         WHERE timestamp_rfc3339 >= ?1 \
                         ORDER BY timestamp_rfc3339 DESC \
                         LIMIT ?2",
                    )
                    .context("Failed to prepare range list query.")?;
                let iter = stmt
                    .query_map(params![since, lim as i64], map_row)
                    .context("Failed to run range list query.")?;
                for row in iter {
                    out.push(row.context("Failed to read a row while listing range entries.")?);
                }
            }
            (Some(since), None, None) => {
                let mut stmt = self
                    .conn
                    .prepare(
                        "SELECT id, timestamp_rfc3339, location, activity, notes \
                         FROM entries \
                         WHERE timestamp_rfc3339 >= ?1 \
                         ORDER BY timestamp_rfc3339 DESC",
                    )
                    .context("Failed to prepare range list query.")?;
                let iter = stmt
                    .query_map(params![since], map_row)
                    .context("Failed to run range list query.")?;
                for row in iter {
                    out.push(row.context("Failed to read a row while listing range entries.")?);
                }
            }
            (None, Some(until), Some(lim)) => {
                let mut stmt = self
                    .conn
                    .prepare(
                        "SELECT id, timestamp_rfc3339, location, activity, notes \
                         FROM entries \
                         WHERE timestamp_rfc3339 <= ?1 \
                         ORDER BY timestamp_rfc3339 DESC \
                         LIMIT ?2",
                    )
                    .context("Failed to prepare range list query.")?;
                let iter = stmt
                    .query_map(params![until, lim as i64], map_row)
                    .context("Failed to run range list query.")?;
                for row in iter {
                    out.push(row.context("Failed to read a row while listing range entries.")?);
                }
            }
            (None, Some(until), None) => {
                let mut stmt = self
                    .conn
                    .prepare(
                        "SELECT id, timestamp_rfc3339, location, activity, notes \
                         FROM entries \
                         WHERE timestamp_rfc3339 <= ?1 \
                         ORDER BY timestamp_rfc3339 DESC",
                    )
                    .context("Failed to prepare range list query.")?;
                let iter = stmt
                    .query_map(params![until], map_row)
                    .context("Failed to run range list query.")?;
                for row in iter {
                    out.push(row.context("Failed to read a row while listing range entries.")?);
                }
            }
            (None, None, _) => return self.list_slice(limit),
        }

        Ok(out)
    }

    /// Fuzzy match on location, activity, and note text.
    /// Matching is case-insensitive ordered subsequence; see `fuzzy_match` in this module.
    pub fn search(&self, query: &str) -> Result<Vec<Entry>> {
        let q = query.trim();
        let all = self.list_slice(None)?;
        if q.is_empty() {
            return Ok(all);
        }
        let mut out = Vec::with_capacity(all.len());
        for e in all {
            if fuzzy_match(e.location.as_ref(), q)
                || fuzzy_match(e.activity.as_ref(), q)
                || e.notes
                    .as_deref()
                    .is_some_and(|n| fuzzy_match(n, q))
            {
                out.push(e);
            }
        }
        Ok(out)
    }

    /// Loads one entry by full UUID or a unique short hex prefix.
    pub fn get_by_id(&self, id_query: &str) -> Result<Entry> {
        let id = self.resolve_id(id_query)?;
        let mut stmt = self
            .conn
            .prepare(
                "SELECT id, timestamp_rfc3339, location, activity, notes \
                 FROM entries WHERE id = ?1",
            )
            .context("Failed to prepare entry lookup query.")?;
        stmt
            .query_row(params![id.as_str()], map_row)
            .optional()
            .context("Failed to look up entry by ID.")?
            .ok_or_else(|| {
                anyhow::anyhow!(
                    "No entry found for ID {:?}.",
                    id_query.trim()
                )
            })
    }

    /// Deletes by full UUID or a unique short hex prefix.
    pub fn delete_by_id(&mut self, id_query: &str) -> Result<()> {
        let needle = id_query.trim();
        let id = self.resolve_id(id_query)?;

        let n = self
            .conn
            .execute(
                "DELETE FROM entries WHERE id = ?1",
                params![id.as_str()],
            )
            .context("Failed to delete journal entry.")?;

        if n == 0 {
            bail!("No entry found with ID {}.", needle);
        }
        if n != 1 {
            bail!("Unexpected delete count {} for ID {}.", n, needle);
        }
        Ok(())
    }

    fn resolve_id(&self, id_query: &str) -> Result<String> {
        let needle = id_query.trim();
        if needle.is_empty() {
            bail!("Please provide an entry ID (short or full UUID).");
        }

        if let Ok(uuid) = Uuid::parse_str(needle) {
            return Ok(uuid.to_string());
        }

        let compact: String = needle.chars().filter(|c| *c != '-').collect();
        let lc = compact.to_lowercase();
        let mut stmt = self
            .conn
            .prepare(
                "SELECT id FROM entries \
                 WHERE lower(replace(id, '-', '')) LIKE ?1 || '%'",
            )
            .context("Failed to prepare ID lookup query.")?;
        let ids: Vec<String> = stmt
            .query_map(params![lc.as_str()], |row| row.get(0))
            .context("Failed to resolve entry ID.")?
            .collect::<std::result::Result<_, _>>()
            .context("Failed to read ID row while resolving entry.")?;

        match ids.len() {
            0 => bail!("No entry found matching ID prefix \"{}\".", needle),
            1 => Ok(ids[0].clone()),
            _ => bail!(
                "Multiple entries match \"{}\". Use the full UUID to disambiguate.",
                needle
            ),
        }
    }
}

/// Serializes entries as pretty JSON (order of the slice is preserved; use newest-first from [`Journal::list_slice`] for exports).
pub fn entries_to_json(entries: &[Entry]) -> Result<String> {
    #[derive(Serialize)]
    struct Row {
        id: String,
        timestamp: String,
        location: String,
        activity: String,
        notes: Option<String>,
    }

    let rows: Vec<Row> = entries
        .iter()
        .map(|e| Row {
            id: e.id.to_string(),
            timestamp: e.timestamp.to_rfc3339(),
            location: e.location.to_string(),
            activity: e.activity.to_string(),
            notes: e.notes.clone(),
        })
        .collect();

    serde_json::to_string_pretty(&rows).context("Failed to serialize journal export.")
}

fn map_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<Entry> {
    let id_str: String = row.get(0)?;
    let ts_str: String = row.get(1)?;
    let location: String = row.get(2)?;
    let activity: String = row.get(3)?;
    let notes: Option<String> = row.get(4)?;

    let id = Uuid::parse_str(&id_str).map_err(|e| {
        rusqlite::Error::FromSqlConversionFailure(0, rusqlite::types::Type::Text, Box::new(e))
    })?;
    let dt = DateTime::parse_from_rfc3339(&ts_str).map_err(|e| {
        rusqlite::Error::FromSqlConversionFailure(1, rusqlite::types::Type::Text, Box::new(e))
    })?;
    let timestamp = dt.with_timezone(&Local);

    Ok(Entry {
        id,
        timestamp,
        location: Location::new(location),
        activity: Activity::new(activity),
        notes,
    })
}

/// Case-insensitive ordered subsequence match (simple fuzzy search without extra dependencies).
fn fuzzy_match(haystack: &str, query: &str) -> bool {
    let haystack: String = haystack.to_lowercase();
    let query: String = query.to_lowercase();
    let mut chars = haystack.chars();
    for qc in query.chars() {
        let mut found = false;
        for c in chars.by_ref() {
            if c == qc {
                found = true;
                break;
            }
        }
        if !found {
            return false;
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn memory_journal() -> Journal {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch(CREATE_ENTRIES_SQL).unwrap();
        Journal { conn }
    }

    #[test]
    fn fuzzy_subsequence() {
        assert!(fuzzy_match("Coffee Shop Downtown", "cof dt"));
        assert!(!fuzzy_match("ab", "ba"));
    }

    #[test]
    fn search_includes_notes() {
        let mut j = memory_journal();
        j.add(
            Activity::new("Planning"),
            Location::new("Home"),
            Some("follow up with finance".into()),
        )
        .unwrap();
        let hits = j.search("fupfin").unwrap();
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].activity.as_ref(), "Planning");
    }

    #[test]
    fn add_list_delete_roundtrip() {
        let mut j = memory_journal();
        j.add(Activity::new("Reading"), Location::new("Library"), Some("notes".into()))
            .unwrap();
        let list = j.list_slice(Some(10)).unwrap();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].activity, Activity::new("Reading"));
        j.delete_by_id(&list[0].short_id()).unwrap();
        assert!(j.list_slice(None).unwrap().is_empty());
    }

    #[test]
    fn get_by_id_returns_note() {
        let mut j = memory_journal();
        let added = j
            .add(
                Activity::new("Walk"),
                Location::new("Park"),
                Some("bring water".into()),
            )
            .unwrap();
        let got = j.get_by_id(&added.short_id()).unwrap();
        assert_eq!(got.id, added.id);
        assert_eq!(got.notes.as_deref(), Some("bring water"));
    }

    #[test]
    fn entries_to_json_is_valid_array() {
        let mut j = memory_journal();
        j.add(Activity::new("A"), Location::new("L"), None).unwrap();
        let entries = j.list_slice(None).unwrap();
        let json = entries_to_json(&entries).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert!(parsed.is_array());
        assert_eq!(parsed.as_array().unwrap().len(), 1);
        assert_eq!(parsed[0]["activity"], "A");
        assert_eq!(parsed[0]["location"], "L");
    }

    #[test]
    fn list_between_filters_rfc3339_bounds() {
        let j = memory_journal();
        j.conn
            .execute(
                "INSERT INTO entries (id, timestamp_rfc3339, location, activity, notes) VALUES (?1, ?2, ?3, ?4, ?5)",
                params![
                    Uuid::new_v4().to_string(),
                    "2026-04-10T08:00:00+00:00",
                    "Office",
                    "Focus",
                    Option::<String>::None,
                ],
            )
            .unwrap();
        j.conn
            .execute(
                "INSERT INTO entries (id, timestamp_rfc3339, location, activity, notes) VALUES (?1, ?2, ?3, ?4, ?5)",
                params![
                    Uuid::new_v4().to_string(),
                    "2026-04-20T08:00:00+00:00",
                    "Cafe",
                    "Write",
                    Option::<String>::None,
                ],
            )
            .unwrap();

        let entries = j
            .list_between(
                Some("2026-04-15T00:00:00+00:00"),
                Some("2026-04-30T00:00:00+00:00"),
                None,
            )
            .unwrap();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].activity.as_ref(), "Write");
    }

    #[test]
    fn import_json_merge_and_replace() {
        let mut j = memory_journal();
        j.add(Activity::new("Existing"), Location::new("Desk"), None)
            .unwrap();

        let payload = serde_json::json!([
            {
                "id": Uuid::new_v4().to_string(),
                "timestamp": "2026-04-20T08:00:00+00:00",
                "location": "Cafe",
                "activity": "Write",
                "notes": "draft"
            }
        ])
        .to_string();

        let merged = j.import_json(&payload, false).unwrap();
        assert_eq!(merged, 1);
        assert_eq!(j.list_slice(None).unwrap().len(), 2);

        let replaced = j.import_json(&payload, true).unwrap();
        assert_eq!(replaced, 1);
        let list = j.list_slice(None).unwrap();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].activity.as_ref(), "Write");
    }

    #[test]
    fn open_creates_schema_on_disk() {
        let dir = std::env::temp_dir().join(format!(
            "locasta_test_{}",
            Uuid::new_v4().simple()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let db = dir.join("test.db");
        {
            let _j = Journal::open(&db).unwrap();
        }
        assert!(db.exists());
        let _j2 = Journal::open(&db).unwrap();
        std::fs::remove_dir_all(&dir).expect("should remove temp test directory");
    }
}
