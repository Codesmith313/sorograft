# Changelog

All notable changes to this project are documented here. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project uses [Semantic Versioning](https://semver.org/).

## [Unreleased]

### Added

- `check` reads either build from standard input when its path is `-` (#25).
- `sorograft check <old.wasm> <new.wasm>`: compares two builds of a Soroban contract and reports storage, interface, error-code and event compatibility, with stable rule ids SG001–SG304.
- Struct rules that depend on the soroban-sdk version of the new build, read from `contractmetav0`: on soroban-sdk 29+, adding an `Option` field or removing a field is safe.
- `sorograft inspect <wasm>`: prints the interface sorograft reads.
- Text, Markdown and JSON output; exit codes 0 / 1 / 2; `--deny-warnings`.
- A composite GitHub Action (`action.yml`).
- Example contracts (`examples/vault-*`) and their builds as test fixtures.
- A hint with the `stellar contract fetch` command when a path is really a contract ID (#59).
- `sorograft completions <bash|zsh|fish|powershell|elvish>` (#7).
- Coloured severities in terminal output; `NO_COLOR` turns it off (#9).
- Text and Markdown reports say which soroban-sdk built each side (#19).
- `sorograft::inspect::text`: the `inspect` listing as a library function (#24).
- `--allow SG004,SG301`: expected findings are listed as *(allowed)* but don't fail the check (#3).
- `--allow RULE:subject` allows a rule for one subject only, e.g. `SG001:legacy_mint` (#4).
- `sorograft explain <rule>` prints a rule's documentation (#8).
- SG009: arguments of the same type reordered, reported as breaking instead of two renames (#37).
- SG204: an error enum renamed with the same codes (info) (#34).
- The JSON report names both builds: `old` and `new` with path and soroban-sdk version (#45).
- `check -f sarif`: SARIF 2.1.0 output for GitHub code scanning (#41).
- `check -f junit`: JUnit XML output for CI dashboards (#48).
- The report order is documented and enforced by a test; the message breaks remaining ties (#51).

### Changed

- `check` reports both paths when neither can be read, and warns when old and new are the same build.
- `inspect` headings show counts, e.g. `functions (5)`.
- Clearer messages for `Option<T>` to `T` fields (SG104) and unit/tuple variant changes (SG112); counts in the verdict line are pluralised.
- SG303 explains an event data format change with unchanged fields on its own (#35).
- SG005 is a warning when a function only becomes fallible (`T` to `Result<T, E>`) (#39).
- SG007 shows the old and new constructor arguments (#40).
- Markdown reports fold info findings into a collapsed `<details>` block (#44).
