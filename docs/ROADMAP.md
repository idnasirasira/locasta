# Roadmap

Lightweight backlog for features and maintenance. Reorder or replace as priorities change.

## Ideas (unscheduled)

- **Export / import** — CSV or JSON for backup and scripting.
- **Edit entry** — Update activity, location, note, or timestamp by ID.
- **Richer search** — Include notes; optional SQL-side filter to avoid loading all rows.
- **Tags or categories** — Optional labels on entries (may need schema migration).
- **Config** — Custom DB path or date format via env or config file.
- **Integration tests** — `tests/*.rs` invoking the binary with `assert_cmd` or similar.

## Done (reference)

- Core CRUD: add, list (limit), fuzzy search, delete by short or full ID.
- Platform data dir + auto schema creation.
- Unit tests for fuzzy match, round-trip add/list/delete, on-disk open.

When you ship a user-visible change, add a line under [CHANGELOG.md](../CHANGELOG.md).
