# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- Developer documentation: `docs/ARCHITECTURE.md`, `docs/ROADMAP.md`, and this changelog.

### Changed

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
