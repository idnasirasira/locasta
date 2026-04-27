# Roadmap

Lightweight backlog. Reorder, reprioritize, or move items to **Done** as you ship.

## Priority legend

| Tag | Meaning |
|-----|---------|
| **P1 — Next** | Small–medium scope, fits the current SQLite + CLI design; **best next tasks** when you have a short sprint. |
| **P2 — Soon** | Useful but needs clearer product decisions or more code than P1. |
| **P3 — Later** | Schema changes, heavier UX, or niche; tackle after core workflows feel complete. |

Pick work from **P1** first unless you have a strong reason not to.

## Ideas (unscheduled)

### P1 — Next

- **Import JSON** — Restore from `export` JSON; decide **replace-all vs merge** and validate shape/version up front.
- **Machine-readable list/search** — e.g. `--format json` (or global output flag) for scripting without dumping the whole DB via `export`.
- **Time-range list** — `list --since` / `--until` (ISO dates or RFC3339) in SQL so large journals stay cheap.
- **Search includes notes** — Extend fuzzy filter to `notes`; optional SQL `WHERE` later to avoid loading all rows.

### P2 — Soon

- **Edit entry** — Update activity, location, note, or timestamp by ID (same ID rules as `show` / `delete`).
- **Stats** — Optional `stats` subcommand: counts, top locations/activities, simple time histogram (read-only queries).
- **Quick templates** — Preset labels or `add`-shortcuts (e.g. default location) via config or flags; keep scope small.
- **Config file / prefs** — Beyond `--db` / `LOCASTA_DB`: date format, default `list` limit, truncation length for notes in tables.

### P3 — Later

- **Tags or categories** — Labels on entries; needs **schema migration** and stable tagging rules.
- **Schema migrations** — `PRAGMA user_version` (or similar) and versioned `CREATE/ALTER` steps for any new columns/tables.
- **Privacy / sensitive notes** — Redaction in logs, optional encryption, or separate “vault” store; **high design + security** cost.

## Done (reference)

- **`locasta self check` / `self upgrade`** — GitHub Releases latest vs current semver; hints only (no binary self-replace).
- **`locasta completions <shell>`** — generate completion scripts to stdout via `clap_complete`.
- **Integration tests** — `tests/cli_smoke.rs` with `assert_cmd` + `predicates` for end-to-end CLI flows.
- Core CRUD: add, list (limit), fuzzy search, show, delete by short or full ID.
- JSON **export** to stdout; list/search table shows notes (truncated in grid).
- Optional DB path: `--db`, `LOCASTA_DB`, default platform data dir.
- Platform data dir + auto schema creation.
- Unit tests for fuzzy match, round-trip add/list/delete, on-disk open, get_by_id, export JSON.

When you ship a user-visible change, add a line under [CHANGELOG.md](../CHANGELOG.md).
