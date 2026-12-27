# Contributing to sorograft

sorograft is part of the [Stellar Wave](https://www.drips.network/wave/stellar) program on Drips. The work is split into six modules so several people can work at once without colliding, and every task is a scoped issue in [ISSUES.md](ISSUES.md).

Everyone taking part is expected to follow the [Code of Conduct](CODE_OF_CONDUCT.md).

## Setup

You need Rust 1.91 or later. You do **not** need stellar-cli unless you change the example contracts: the tests use the committed `fixtures/*.wasm`.

```sh
git clone https://github.com/<you>/sorograft && cd sorograft
cargo test
cargo run -- check fixtures/vault-v1.wasm fixtures/vault-v2-breaking.wasm
```

Before you push:

```sh
cargo fmt --all
cargo clippy --all-targets -- -D warnings
cargo test
```

## Claiming an issue

1. Pick an open issue from [ISSUES.md](ISSUES.md) or the [issue list](https://github.com/sorograft-labs/sorograft/issues). New here? Look for [`good first issue`](https://github.com/sorograft-labs/sorograft/issues?q=is%3Aissue+is%3Aopen+label%3A%22good+first+issue%22).
2. **Comment on it to claim it, and wait until you are assigned** before you start. Unassigned PRs may be closed so that two people don't do the same work.
3. Open **one PR per issue**, with `Closes #N` in the description.
4. If an issue says it overlaps another (for example "Overlaps #12"), read both and say in your PR how you handled it.

If you go quiet for a week after being assigned, the issue may be reassigned. Just say so if you need more time.

## Module map

| Module | Paths | Label |
|---|---|---|
| 1 — Core & CLI | `src/main.rs`, `src/lib.rs` | `module:core` |
| 2 — Spec reading | `src/spec.rs`, `src/model.rs` | `module:spec` |
| 3 — Rules | `src/compare.rs`, `docs/rules.md` | `module:rules` |
| 4 — Report | `src/report.rs` | `module:report` |
| 5 — Inputs | where builds come from (new code) | `module:inputs` |
| 6 — DX, CI & docs | `docs/`, `examples/`, `fixtures/`, `action.yml`, `.github/` | `module:dx` |

Stay inside one module where you can. Start PR titles with the module: `rules: detect ...`, `report: ...`.

## Rules for rules

A compatibility rule is only useful if it is right. Every new or changed rule needs:

- a stable id in the right range: SG0xx interface, SG1xx storage, SG2xx errors, SG3xx events;
- a section in `docs/rules.md` that says what breaks on chain and why;
- a unit test in `src/compare.rs`, and, where it matters, an example contract change.

**Do not invent Soroban behaviour.** If a rule depends on how soroban-sdk encodes or decodes a value, link the soroban-sdk or soroban-env source in the PR, or show a test. Severity follows deployed reality: *breaking* means something that works today stops working.

## Public formats

The JSON output (`format_version`) and the rule ids are public: people script against them. Adding a JSON field is fine. Renaming or removing one, or reusing a rule id, is a breaking change and needs `breaking(...)` in the PR title.

## Changing the example contracts

Edit `examples/<name>/src/lib.rs`, rebuild with `stellar contract build` in that directory, and copy `target/wasm32v1-none/release/<name>.wasm` over `fixtures/<name>.wasm`. Fixtures are the only binary files the malware guard accepts.

## Security

Read [SECURITY.md](SECURITY.md). In short: keep PRs to the files the issue needs. Never add editor config, `build.rs`, `.cargo/config.toml`, or binaries outside `fixtures/`. Dependencies come from crates.io.
