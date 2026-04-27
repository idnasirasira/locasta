# Architecture & conventions

Locasta is a small Rust CLI with a library crate (`src/lib.rs`) and a binary (`src/main.rs`). All persistence and domain types live under [`journal`](../src/journal/mod.rs); the binary only parses arguments, calls `journal`, and renders tables.

## Data flow

```text
main.rs (clap)  →  journal::open_db(optional path)  →  Journal { Connection }
                         ↓
              add / list_slice / search / get_by_id / delete_by_id / entries_to_json
                         ↓
              SQLite file: locasta.db by default, or `--db` / `LOCASTA_DB`
```

- **DB path** — [`paths.rs`](../src/journal/paths.rs): `open_db(None)` uses `directories::BaseDirs::data_local_dir()` + `locasta/locasta.db`. `open_db(Some(path))` uses that file; parent dirs are created on first open (except `:memory:`).
- **Schema** — Single table `entries`: `id` (UUID text), `timestamp_rfc3339`, `location`, `activity`, `notes`. Created in `Journal::open` via `CREATE TABLE IF NOT EXISTS`.
- **Time** — Stored as RFC 3339; loaded with `DateTime::parse_from_rfc3339` and converted to `Local` for display.

## Module map

| Path | Role |
|------|------|
| [`src/lib.rs`](../src/lib.rs) | Exposes `journal` as the public API for tests and embedding. |
| [`src/main.rs`](../src/main.rs) | CLI: `Cli` / `Commands`, table output (`tabled`, `colored`). |
| [`journal/mod.rs`](../src/journal/mod.rs) | `Journal`, SQL, `fuzzy_match`, row mapping. |
| [`journal/entry.rs`](../src/journal/entry.rs) | `Entry`, `Location`, `Activity` newtypes, `short_id()`. |
| [`journal/paths.rs`](../src/journal/paths.rs) | `open_default()`, `open_db()`, path helpers. |

## Conventions

### Entry IDs

- Full UUID string (with hyphens) or **short ID**: first **8** hex digits of the compact form (`Entry::short_id`), no hyphens.
- **Show, delete** accept either form. Prefix lookup strips hyphens, lowercases, and must match **exactly one** row; otherwise the user must pass the full UUID. `get_by_id` and `delete_by_id` share the same resolution rules.

### Search (`search`)

- **In-memory filter** after `list_slice(None)`: loads all rows, then keeps entries where `fuzzy_match` holds for **location or activity** only (**notes are never searched**).
- **Fuzzy** means case-insensitive **ordered subsequence**: query characters must appear in order in the haystack, not necessarily adjacent. Implemented in `fuzzy_match` in `journal/mod.rs`.

### Errors

- Library and CLI use **`anyhow::Result`** with `.context()` for user-facing messages.

## Adding a subcommand

1. Add a variant to `Commands` in `main.rs` with `clap` attributes and doc comments (they show in `--help`).
2. Add a `match` arm: obtain or mutate `Journal` as needed.
3. If the behavior is more than presentation, add a method on `Journal` (or a pure helper in `journal`) and keep SQL / domain rules there.
4. Add a **unit test** under `#[cfg(test)]` in the relevant module when behavior is non-trivial.

## API docs locally

```bash
cargo doc --open --no-deps
```

Public items in `journal` already carry rustdoc where it matters (`Journal::open`, `add`, `list_slice`, etc.).

## Tests

Integration-style checks for `Journal` live in `journal/mod.rs` under `mod tests` (in-memory DB, temp dir for `open`). Run:

```bash
cargo test
```
