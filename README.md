# Locasta

Minimal **location + activity** journal for the terminal. Data is stored in **`locasta.db`** (SQLite) under your platform data directory (via the `directories` crate): on Linux typically `~/.local/share/locasta/`, on macOS `~/Library/Application Support/locasta/`. The `entries` table is created automatically on first run.

Use a different file with **`--db /path/to/file.db`** or the environment variable **`LOCASTA_DB`** (the flag wins if both are set). Parent directories are created when needed.

## Install

From this repository:

```bash
cargo install --path .
```

Or build and run locally:

```bash
cargo build --release
./target/release/locasta --help
```

The `[package] repository` URL in `Cargo.toml` points at GitHub; **`locasta self check`** uses the public API to compare your binary version with the **latest published Release** (needs network). **`locasta self upgrade`** prints the release page and typical `git pull` / `cargo install` steps—it does **not** download or replace the binary.

## Usage

**Add an entry** (time is captured automatically):

```bash
locasta add "Deep work" --at "Home office" --note "Rust project"
```

**List recent entries** (newest first; optional limit; notes appear truncated in the table):

```bash
locasta list
locasta list --limit 10
locasta list --since 2026-04-01 --until 2026-04-30
locasta list --since 2026-04-27T08:00:00+07:00
locasta list --format json
```

**Show one entry** in full (including note) by short ID or full UUID:

```bash
locasta show a1b2c3d4
```

**Search** (fuzzy match on location, activity, and notes):

```bash
locasta search cafe
locasta search cafe --format json
```

**Export** all entries as pretty JSON to stdout (newest first):

```bash
locasta export > backup.json
```

**Import** from an export-compatible JSON file:

```bash
locasta import backup.json
locasta import backup.json --replace
cat backup.json | locasta import -
```

**Delete** by short ID (first 8 hex digits) or full UUID:

```bash
locasta delete a1b2c3d4
locasta delete 550e8400-e29b-41d4-a716-446655440000
```

**Check for a newer GitHub Release** (semver compare; requires at least one published release on the repo):

```bash
locasta self check
locasta self upgrade
```

**Generate shell completions** to stdout:

```bash
locasta completions bash
locasta completions zsh > ~/.zsh/completions/_locasta
```

## Stack

Rust, `clap`, `clap_complete`, `chrono`, `uuid`, `rusqlite`, `serde`, `serde_json`, `semver`, `ureq`, `tabled`, `anyhow`, `directories`, `colored`.

## Testing

```bash
cargo test
```

The suite includes module-level unit tests plus CLI integration tests in `tests/` (using `assert_cmd` and `predicates`).

## Developer docs

- [Architecture & conventions](docs/ARCHITECTURE.md) — module layout, data flow, adding a subcommand.
- [Roadmap](docs/ROADMAP.md) — backlog ideas.
- [Changelog](CHANGELOG.md) — release notes.
