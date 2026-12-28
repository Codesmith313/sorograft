# Module: core

**Code:** `src/main.rs` (CLI), `src/lib.rs` (library entry point). **Label:** `module:core`

The CLI is built with clap's derive API. `check` loads both wasm files with `spec::load`, runs `compare::compare`, prints with the chosen `report` function, and maps the `report::Verdict` to an exit code: 0 compatible, 1 breaking (or warnings with `--deny-warnings`), 2 bad input. `inspect` prints one interface with `sorograft::inspect::text`.

Everything is usable as a library too: `sorograft::spec`, `sorograft::compare`, `sorograft::report` and `sorograft::inspect` are public, and the crate docs show a three-line example.

Good first work here: new flags (an allow-list of rule ids, a config file) and nicer error messages. See [ISSUES.md](https://github.com/sorograft-labs/sorograft/blob/main/ISSUES.md#module-1--core--cli).
