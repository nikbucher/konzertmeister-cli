# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- `km completions <shell>` — print a tab completion script for bash, zsh, fish, elvish or PowerShell
- `leaderOnlyDescription` in the JSON output of `km appointment list` and `km appointment create`
- `membershipSubOrgs` in the JSON output of `km member list`

### Changed

- `km appointment list` rejects `--published` together with `--unpublished`
- `km appointment list` shows `createdAt` and the meeting time in the appointment's timezone, unless `--utc` is set

### Fixed

- Unreadable or nonexistent dates are rejected before a request is sent, also when they carry an offset
- An invalid `--prop-date` value names its data field instead of `--start`
- A configuration file that cannot be parsed no longer shows its content, which could include an API key, in the error message

## [0.3.0] - 2026-10-18

### Added

- `--version` / `-V` — print the installed CLI version
- `just` recipes for common development tasks

### Changed

- Updated dependencies, including comfy-table 8

### Fixed

- Table styling compatibility with comfy-table 8

## [0.2.0] - 2026-09-29

### Added

- `appointment list` / `appointment create` — appointment commands grouped under `appointment`
- `member list` — list association members with data fields, filter by `--mail`
- `member add` / `member update` — add or update members, including data fields via `--prop-string`, `--prop-number`, `--prop-date`, `--prop-bool`, with `--dry-run` preview
- `reply list` — list replies to an appointment, filter by `--reply positive|maybe|negative|unanswered`
- `attendance list` — list recorded attendance for an appointment, filter by `--attending` or `--absent`

### Removed

- **BREAKING:** top-level `list` and `create` commands — use `km appointment list` and `km appointment create` instead

## [0.1.0] - 2026-03-12

### Added

- `config set` — create and manage association profiles with API key and creator email
- `config default` — set a default profile for all commands
- `config edit` — open config file in `$EDITOR`
- `config path` — print config file location
- `list` — list appointments with filters (date range, type, active/cancelled, published/unpublished, tags)
- `list` — auto-pagination, sorting by start date or deadline, JSON and table output
- `create` — create appointments from templates with `--dry-run` preview
- Local timezone handling for naive datetime inputs
- Secure config storage with restricted file permissions (600)
