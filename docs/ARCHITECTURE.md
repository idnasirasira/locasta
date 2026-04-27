# Architecture & conventions

Locasta is a small Rust CLI with a library crate (`src/lib.rs`) and a binary (`src/main.rs`). Persistence lives under [`journal`](../src/journal/mod.rs). Update checks live under [`update`](../src/update.rs) (GitHub Releases API). The binary parses arguments, opens the DB when needed, calls `journal`, and renders tables.

## Data flow

```text
main.rs (clap)  →  journal::open_db(optional path)  →  Journal { Connection }
                         ↓
              add / list_slice / search / get_by_id / delete_by_id / entries_to_json / import_json
                         ↓
              SQLite file: locasta.db by default, or `--db` / `LOCASTA_DB`
```

- **DB path** — [`paths.rs`](../src/journal/paths.rs): `open_db(None)` uses `directories::BaseDirs::data_local_dir()` + `locasta/locasta.db`. `open_db(Some(path))` uses that file; parent dirs are created on first open (except `:memory:`).
- **Schema** — Single table `entries`: `id` (UUID text), `timestamp_rfc3339`, `location`, `activity`, `notes`. Created in `Journal::open` via `CREATE TABLE IF NOT EXISTS`.
- **Time** — Stored as RFC 3339; loaded with `DateTime::parse_from_rfc3339` and converted to `Local` for display.

## Module map

| Path | Role |
|------|------|
| [`src/lib.rs`](../src/lib.rs) | Exposes `journal` and `update` for tests and embedding. |
| [`src/main.rs`](../src/main.rs) | CLI: `Cli` / `Commands`, `self` and `completions` (no DB), table output (`tabled`, `colored`). |
| [`src/update.rs`](../src/update.rs) | GitHub `releases/latest`, semver compare, `repository` URL → owner/repo. |
| [`journal/mod.rs`](../src/journal/mod.rs) | `Journal`, SQL, `fuzzy_match`, row mapping. |
| [`journal/entry.rs`](../src/journal/entry.rs) | `Entry`, `Location`, `Activity` newtypes, `short_id()`. |
| [`journal/paths.rs`](../src/journal/paths.rs) | `open_default()`, `open_db()`, path helpers. |

## Conventions

### Entry IDs

- Full UUID string (with hyphens) or **short ID**: first **8** hex digits of the compact form (`Entry::short_id`), no hyphens.
- **Show, delete** accept either form. Prefix lookup strips hyphens, lowercases, and must match **exactly one** row; otherwise the user must pass the full UUID. `get_by_id` and `delete_by_id` share the same resolution rules.

### Search (`search`)

- **In-memory filter** after `list_slice(None)`: loads all rows, then keeps entries where `fuzzy_match` holds for **location, activity, or note text**.
- **Fuzzy** means case-insensitive **ordered subsequence**: query characters must appear in order in the haystack, not necessarily adjacent. Implemented in `fuzzy_match` in `journal/mod.rs`.

### Errors

- Library and CLI use **`anyhow::Result`** with `.context()` for user-facing messages.

## Adding a subcommand

1. Add a variant to `Commands` in `main.rs` with `clap` attributes and doc comments (they show in `--help`).
2. If the command **must not open SQLite** (e.g. `self`), handle it in `run()` before `open_db` and return early.
3. Add a `match` arm: obtain or mutate `Journal` as needed.
4. If the behavior is more than presentation, add a method on `Journal` (or a pure helper in `journal` / `update`) and keep SQL / HTTP rules there.
5. Add a **unit test** under `#[cfg(test)]` in the relevant module when behavior is non-trivial.

## API docs locally

```bash
cargo doc --open --no-deps
```

Public items in `journal` already carry rustdoc where it matters (`Journal::open`, `add`, `list_slice`, etc.).

## Tests

- `journal/mod.rs` contains unit/integration-style checks for `Journal` (in-memory DB, temp dir for `open`).
- `tests/cli_smoke.rs` covers end-to-end CLI behavior (`add/list/search/show/delete`, plus `self check` failure guidance).

Run:

```bash
cargo test
```
