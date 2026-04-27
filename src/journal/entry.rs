use std::fmt;
use std::ops::Deref;

use chrono::{DateTime, Local};
use uuid::Uuid;

/// Physical or logical place for a journal entry. Distinct from [`Activity`] at compile time.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Location(String);

impl Location {
    pub fn new(text: impl Into<String>) -> Self {
        Self(text.into())
    }
}

impl Deref for Location {
    type Target = str;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl fmt::Display for Location {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl AsRef<str> for Location {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

/// What you were doing. Distinct from [`Location`] at compile time.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Activity(String);

impl Activity {
    pub fn new(text: impl Into<String>) -> Self {
        Self(text.into())
    }
}

impl Deref for Activity {
    type Target = str;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl fmt::Display for Activity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl AsRef<str> for Activity {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

/// One captured moment: where you were and what you were doing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub id: Uuid,
    pub timestamp: DateTime<Local>,
    pub location: Location,
    pub activity: Activity,
    pub notes: Option<String>,
}

impl Entry {
    /// Builds a new entry with a fresh id and the current local time.
    ///
    /// # Examples
    ///
    /// ```
    /// use locasta::journal::{Activity, Entry, Location};
    ///
    /// let e = Entry::new(
    ///     Location::new("Café"),
    ///     Activity::new("Sketching"),
    ///     None,
    /// );
    /// assert_eq!(e.location.as_ref(), "Café");
    /// ```
    pub fn new(location: Location, activity: Activity, notes: Option<String>) -> Self {
        Self {
            id: Uuid::new_v4(),
            timestamp: Local::now(),
            location,
            activity,
            notes,
        }
    }

    /// Short hex prefix suitable for display, [`Journal::get_by_id`](crate::journal::Journal::get_by_id), and [`Journal::delete_by_id`](crate::journal::Journal::delete_by_id).
    pub fn short_id(&self) -> String {
        self.id.simple().to_string()[..8].to_string()
    }
}
