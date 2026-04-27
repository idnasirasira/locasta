# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.3.0] — 2026-04-27

### Added

- `list` and `search` now accept `--format table|json` for script-friendly output.
- `list` now supports date/timestamp ranges with `--since` and `--until` (YYYY-MM-DD or RFC3339).
- `search` now also matches note text (in addition to location and activity).
- `locasta completions <shell>` outputs completion scripts (bash, zsh, fish, powershell, elvish).
- Integration tests in `tests/cli_smoke.rs` for core CLI flow and `self check` guidance.
- `import <file|-> [--replace]` restores export-compatible JSON into SQLite (merge-by-id or replace-all).

## [0.2.0] — 2026-04-28

### Added

- Developer documentation: `docs/ARCHITECTURE.md`, `docs/ROADMAP.md`, and this changelog.
- CLI: `show` (full entry including note), `export` (pretty JSON to stdout).
- `locasta self check` / `self upgrade`: compare this binary to the latest **GitHub Release** (public API); `upgrade` prints install hints only (no auto binary replace).
- Optional database path: global `--db` and env `LOCASTA_DB` via `journal::open_db`.
- `Cargo.toml` `[package] repository` for the GitHub repo used by `self` commands.
- Library module `src/update.rs`: `fetch_latest_release`, `check_latest_release`, GitHub URL parsing; deps `ureq`, `semver`.
- `Journal::get_by_id`, shared ID resolution for get/delete, and `journal::entries_to_json`.
- List/search table includes a **Note** column (long notes truncated for layout).

### Changed

- `docs/ROADMAP.md`: P1/P2/P3 priority legend, grouped backlog, and extra idea lines.
- CLI `--help` tagline: drop “Swiss-editorial”; describe the tool plainly (terminal + SQLite).
- CLI prints anyhow error chains (`{:#}`) and exits with status 1 on failure.
- Deduplicated table row building for `list` and `search`; `add` avoids cloning strings before insert.
- Documented that search only covers location and activity (README, `--help`, rustdoc).

### Fixed

- Disk journal test now fails loudly if the temp directory cannot be removed.

## [0.1.0] — 2026-04-27

### Added

- CLI: `add`, `list`, `search`, `delete`.
- SQLite storage under platform data directory (`locasta.db`).
- Unit tests for journal behavior.
