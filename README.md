# sorograft

**Catch breaking Soroban contract upgrades before they reach mainnet.** sorograft compares the contract you have deployed with the build that will replace it. It reports every change that would break data already in storage, existing callers, error handling or event consumers.

It complements the official tooling and replaces none of it. `stellar contract build` produces the wasm, `stellar contract fetch` gets the deployed one, and `env.deployer().update_current_contract_wasm()` performs the upgrade. sorograft answers the question in between: *is this upgrade safe?*

[![CI](https://github.com/sorograft-labs/sorograft/actions/workflows/ci.yml/badge.svg)](https://github.com/sorograft-labs/sorograft/actions/workflows/ci.yml)
[![Malware guard](https://github.com/sorograft-labs/sorograft/actions/workflows/malware-guard.yml/badge.svg)](https://github.com/sorograft-labs/sorograft/actions/workflows/malware-guard.yml)
[![License: Apache-2.0](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](LICENSE)

## Why

A Soroban upgrade swaps a contract's code but keeps its address, its storage and everyone who calls it. Nothing checks that the new code can still read the old data. Add one field to a stored `#[contracttype]` struct and every value written before the upgrade stops decoding: the contract traps the first time it reads them.

EVM developers have had this check for years (OpenZeppelin Upgrades, storage-layout diffing). Soroban has not: the [OpenZeppelin Stellar upgradeability docs](https://docs.openzeppelin.com/stellar-contracts/utils/upgradeable) say their framework does not check storage consistency, that a new build has no constructor (it would not run on upgrade), or that it keeps an upgrade entry point. sorograft checks all three.

## Quickstart

```sh
cargo install --locked --git https://github.com/sorograft-labs/sorograft

# The wasm that is deployed today
stellar contract fetch --id C... --network mainnet -o deployed.wasm
# The wasm you are about to upgrade to
stellar contract build

sorograft check deployed.wasm target/wasm32v1-none/release/my_contract.wasm
```

Try it on the example contracts in this repository: no network needed.

```console
$ sorograft check fixtures/vault-v1.wasm fixtures/vault-v2-breaking.wasm
deployed build: soroban-sdk 30.1.0, new build: soroban-sdk 30.1.0
breaking  SG102  storage    Config.cap                       field added (`i128`): values stored before the upgrade lack it and no longer decode; migrate them, or put new data in a new key
breaking  SG122  storage    Status::Paused                   value changed from 1 to 2: stored 1s now mean something else, or nothing
breaking  SG001  interface  balance                          function removed: every existing caller of it will fail
breaking  SG003  interface  deposit(amount)                  argument 2 changed type from `i128` to `u64`
breaking  SG202  errors     VaultError::InsufficientBalance  error code 1 now means `VaultError::Paused`: clients that handle it will misreport the failure
breaking  SG202  errors     VaultError::Paused               error code 2 now means `VaultError::InsufficientBalance`: clients that handle it will misreport the failure
breaking  SG303  events     Deposited                        data changed from map (amount: i128) to map (amount: i128, memo: u32): consumers decoding it will fail
warning   SG004  interface  deposit(from)                    argument 1 renamed from `user` to `from`: calls are positional and still work, but generated bindings and CLI invocations use the name

breaking: this upgrade breaks something that works today (7 breaking, 1 warning, 0 info)
```

The safe upgrade adds a function and an error code and reorders struct fields. Reordering is safe because named structs are stored by field name:

```console
$ sorograft check fixtures/vault-v1.wasm fixtures/vault-v2-safe.wasm --all
deployed build: soroban-sdk 30.1.0, new build: soroban-sdk 30.1.0
info      SG006  interface  total_fee_bps           function added
info      SG203  errors     VaultError::ZeroAmount  error code 3 added

compatible: safe to upgrade (0 breaking, 0 warnings, 2 info)
```

Exit codes: `0` compatible, `1` breaking (or warnings with `--deny-warnings`), `2` bad input. That makes it a one-line CI gate.

## In CI

```yaml
- uses: sorograft-labs/sorograft@main
  with:
    old: fixtures/deployed.wasm   # commit the wasm of each release
    new: target/wasm32v1-none/release/my_contract.wasm
```

The action writes the report to the job summary and fails the job on a breaking change. See [docs/github-action.md](docs/github-action.md).

## What it checks

| Area | Breaking | Warning | Info |
|---|---|---|---|
| **Storage** (`#[contracttype]`) | required struct field added; field retyped; field removed (before soroban-sdk 29); tuple-struct position changed; enum variant removed or payload changed; integer-enum value changed or removed; type removed or changed kind | | `Option` field added or field removed (soroban-sdk 29+, which decodes structs leniently), field made `Option`, variant or case added, fields reordered, type added |
| **Interface** (functions) | function removed; argument count, type or return type changed; arguments of the same type reordered; `upgrade` removed (no further upgrades possible) | argument renamed (bindings and CLI use names); constructor added or changed (never runs on upgrade) | function added |
| **Errors** (`#[contracterror]`) | an existing code now means something else | code removed | code added |
| **Events** (`#[contractevent]`) | topics or data shape changed | event removed | event added |

Every finding has a stable rule id (`SG102`...). [docs/rules.md](docs/rules.md) explains each one, with the Soroban encoding behind it.

## Architecture

```
 deployed.wasm ─┐                 ┌─────────────┐   ┌─────────────┐   ┌─────────────┐
                ├─► spec (read) ─►│  Interface  │──►│ rules       │──►│ report      │─► text / markdown / json
 new.wasm ──────┘   contractspecv0│  (model)    │   │ (compare)   │   │ + verdict   │   exit code 0 / 1 / 2
                                  └─────────────┘   └─────────────┘   └─────────────┘
```

| Module | Code | What it does |
|---|---|---|
| `core` | `src/main.rs`, `src/lib.rs` | CLI, flags, exit codes |
| `spec` | `src/spec.rs`, `src/model.rs` | Reads the `contractspecv0` section with `soroban-spec` and normalises it |
| `rules` | `src/compare.rs` | The compatibility rules and their severities |
| `report` | `src/report.rs` | Verdict, and text, Markdown and JSON output |
| `inputs` | (planned) | Where builds come from: files today; contract IDs, git refs and source next |
| `dx` | `docs/`, `examples/`, `fixtures/`, `action.yml`, `.github/` | Docs, example contracts, the GitHub Action, CI |

## Configuration

sorograft has no config file yet. Everything is a flag:

| Flag | Default | Meaning |
|---|---|---|
| `-f, --format` | `text` | `text`, `markdown` (PR comments, job summaries) or `json` (scripts) |
| `--deny-warnings` | off | Exit 1 on warnings too, not only on breaking changes |
| `--all` | off | Show info findings (additions) in text output |
| `--allow` | none | Rule ids you expect, e.g. `SG004,SG301`: still listed, but they don't fail the check |

`sorograft inspect <wasm>` prints the interface it reads, which helps when a finding is surprising. More in [docs/configuration.md](docs/configuration.md).

## Limitations

sorograft only sees what the contract spec records. **soroban-sdk 30 drops spec entries for types that no function signature, event or error uses.** A `DataKey` enum used only as a storage key is one of those. Changes to such types are invisible today: in the vault example, `DataKey::Balance(Address)` becoming `Balance(Address, u32)` is not reported. Until [reading types from source](ISSUES.md) lands, any type you store should appear in at least one function's arguments or return type. [docs/limitations.md](docs/limitations.md) lists the other gaps.

## Docs

[Install](docs/install.md) · [Configuration](docs/configuration.md) · [Rules](docs/rules.md) · [GitHub Action](docs/github-action.md) · [Troubleshooting](docs/troubleshooting.md) · [Limitations](docs/limitations.md) · modules: [core](docs/modules/core.md), [spec](docs/modules/spec.md), [rules](docs/modules/rules.md), [report](docs/modules/report.md), [inputs](docs/modules/inputs.md), [dx](docs/modules/dx.md)

## Contributing

sorograft is part of the [Stellar Wave](https://www.drips.network/wave/stellar) program on Drips. Every open task is a scoped issue in [ISSUES.md](ISSUES.md), with a module label and an effort label. Read [CONTRIBUTING.md](CONTRIBUTING.md), comment on an issue to claim it, and wait to be assigned.

## License

[Apache-2.0](LICENSE)
