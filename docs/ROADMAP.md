# Roadmap

Lightweight backlog for features and maintenance. Reorder or replace as priorities change.

## Ideas (unscheduled)

- **Import** — Restore from JSON (pair with `export`).
- **Edit entry** — Update activity, location, note, or timestamp by ID.
- **Richer search** — Include notes; optional SQL-side filter to avoid loading all rows.
- **Tags or categories** — Optional labels on entries (may need schema migration).
- **Config** — Custom date format or other prefs (partial: DB path via `--db` / `LOCASTA_DB`).
- **Integration tests** — `tests/*.rs` invoking the binary with `assert_cmd` or similar.

## Done (reference)

- Core CRUD: add, list (limit), fuzzy search, show, delete by short or full ID.
- JSON **export** to stdout; list/search table shows notes (truncated in grid).
- Optional DB path: `--db`, `LOCASTA_DB`, default platform data dir.
- Platform data dir + auto schema creation.
- Unit tests for fuzzy match, round-trip add/list/delete, on-disk open, get_by_id, export JSON.

When you ship a user-visible change, add a line under [CHANGELOG.md](../CHANGELOG.md).
