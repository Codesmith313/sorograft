# Issues

78 scoped issues, grouped by module and tagged **trivial** / **medium** / **high** by implementation effort, not importance.

Every issue says what is true today (naming real files and functions in this repository), what to change, and how a reviewer knows it is done.

**All of them are filed as [GitHub issues](https://github.com/sorograft-labs/sorograft/issues) with the same numbers.** This file is the readable index; claiming, assignment and discussion happen on GitHub. Read [CONTRIBUTING.md](CONTRIBUTING.md) first.

## Where to start

New here? These are small and have an obvious finished state: [#1](https://github.com/sorograft-labs/sorograft/issues/1), [#2](https://github.com/sorograft-labs/sorograft/issues/2), [#14](https://github.com/sorograft-labs/sorograft/issues/14), [#16](https://github.com/sorograft-labs/sorograft/issues/16), [#27](https://github.com/sorograft-labs/sorograft/issues/27), [#28](https://github.com/sorograft-labs/sorograft/issues/28), [#42](https://github.com/sorograft-labs/sorograft/issues/42), [#43](https://github.com/sorograft-labs/sorograft/issues/43), [#57](https://github.com/sorograft-labs/sorograft/issues/57), [#66](https://github.com/sorograft-labs/sorograft/issues/66), [#70](https://github.com/sorograft-labs/sorograft/issues/70).

Biggest impact: **#54** (read storage types from source: closes the main blind spot) and **#53** (fetch the deployed build by contract ID).

| Module | Issues | trivial | medium | high |
|---|---|---|---|---|
| Module 1 — Core & CLI (`src/main.rs, src/lib.rs`) | 1–13 | 6 | 5 | 2 |
| Module 2 — Spec reading (`src/spec.rs, src/model.rs`) | 14–26 | 9 | 3 | 1 |
| Module 3 — Rules (`src/compare.rs, docs/rules.md`) | 27–40 | 8 | 5 | 1 |
| Module 4 — Report (`src/report.rs`) | 41–52 | 9 | 2 | 1 |
| Module 5 — Inputs (`new: where builds come from`) | 53–65 | 4 | 6 | 3 |
| Module 6 — DX, CI & docs (`docs/, examples/, fixtures/, action.yml, .github/`) | 66–78 | 8 | 5 | 0 |

## Module 1 — Core & CLI

Paths: `src/main.rs, src/lib.rs` · label `module:core`

### trivial

- **[#1](https://github.com/sorograft-labs/sorograft/issues/1) Print the soroban-sdk version sorograft understands in `--version`** (enhancement · good first issue). `sorograft --version` prints only the crate version (clap's `version` attribute in `src/main.rs`). Which spec format it can read depends on the `soroban-spec` and `stellar-xdr` versions pinned in `Cargo.toml`.
- **[#2](https://github.com/sorograft-labs/sorograft/issues/2) Add `--quiet` to `check`** (enhancement · good first issue). `check` always prints the full table. In CI often only the exit code and the verdict line matter.
- **[#5](https://github.com/sorograft-labs/sorograft/issues/5) Exit 2 with a clear message when old and new are the same file** (enhancement). `sorograft check a.wasm a.wasm` reports `compatible`, which is true but almost always a mistake in a CI script.
- **[#7](https://github.com/sorograft-labs/sorograft/issues/7) Generate shell completions** (enhancement). There's no tab completion for subcommands and flags.
- **[#9](https://github.com/sorograft-labs/sorograft/issues/9) Use `NO_COLOR`-aware colours for severities in text output** (enhancement). The text table (`report::text`) is plain. Breaking findings don't stand out in a terminal.
- **[#11](https://github.com/sorograft-labs/sorograft/issues/11) Report both bad paths at once** (bug). `run` in `src/main.rs` loads `old` with `?` before `new`, so when both paths are wrong you only learn about the first.

### medium

- **[#3](https://github.com/sorograft-labs/sorograft/issues/3) Allow-list rules with `--allow SG004,SG301`** (enhancement). Some findings are expected: a team that always regenerates bindings doesn't care about SG004 (argument renamed). Today the only option is ignoring the exit code.
- **[#4](https://github.com/sorograft-labs/sorograft/issues/4) Allow a finding for one subject only** (enhancement). `--allow SG001` (#3) silences every removed function. Usually only one removal is deliberate.
- **[#8](https://github.com/sorograft-labs/sorograft/issues/8) `sorograft explain SG102` prints a rule's documentation** (enhancement). To learn what a rule means you have to open `docs/rules.md` in a browser.
- **[#10](https://github.com/sorograft-labs/sorograft/issues/10) Compare several contracts in one run** (enhancement). A workspace with three contracts needs three `check` invocations and three exit codes to combine.
- **[#12](https://github.com/sorograft-labs/sorograft/issues/12) Publish the library API on docs.rs with examples** (enhancement). `src/lib.rs` has a crate-level example, but `compare`, `report` and `spec` items have little rustdoc. Tools that embed sorograft (the web app, IDE plugins) need it.

### high

- **[#6](https://github.com/sorograft-labs/sorograft/issues/6) Read options from `sorograft.toml`** (enhancement). Every option is a flag (`docs/configuration.md`). A repository that always passes the same `--allow` list and paths has to repeat them in every script.
- **[#13](https://github.com/sorograft-labs/sorograft/issues/13) `sorograft baseline`: record the deployed interface as JSON and compare against it** (enhancement). To compare you need the old wasm file. Some teams don't keep release builds, but they could commit a small JSON description.

## Module 2 — Spec reading

Paths: `src/spec.rs, src/model.rs` · label `module:spec`

### trivial

- **[#14](https://github.com/sorograft-labs/sorograft/issues/14) Show the contract's `rsver` (Rust version) in `inspect`** (enhancement · good first issue). `inspect` prints the soroban-sdk version from `contractmetav0` (`spec::meta(wasm, "rssdkver")`), but not the `rsver` key that records the Rust compiler version, which is useful when reproducing a build.
- **[#15](https://github.com/sorograft-labs/sorograft/issues/15) Keep doc comments from the spec** (enhancement). Spec entries carry `doc` strings (the Rust doc comments), but `spec::from_entries` drops them. `inspect` and reports could show them.
- **[#16](https://github.com/sorograft-labs/sorograft/issues/16) Give a clear error for a wasm that is not a contract** (bug · good first issue). Passing a non-wasm file gives `has no contract spec: reading wasm: ...` with a parser error. It doesn't say the file isn't wasm at all.
- **[#19](https://github.com/sorograft-labs/sorograft/issues/19) Read the soroban-sdk version of the *old* build and show both** (enhancement). `Interface::sdk_version` is read for both builds, but only the new one is used (`lenient_struct_decode`). Users don't see which versions were compared.
- **[#20](https://github.com/sorograft-labs/sorograft/issues/20) Render `Val` as `Val` and document what it means for comparison** (enhancement). `spec::render` maps `ScSpecTypeDef::Val` to `Val`, a type that accepts anything. A change from `u32` to `Val` is reported as breaking (SG003) although every old call still works.
- **[#22](https://github.com/sorograft-labs/sorograft/issues/22) Show spec shaking status in `inspect`** (enhancement). soroban-sdk 30 shakes unused types out of the spec (`docs/limitations.md`). Users can't tell whether a missing type was shaken out or never existed.
- **[#23](https://github.com/sorograft-labs/sorograft/issues/23) Sort `inspect` output consistently and add counts** (enhancement). `inspect_text` in `src/main.rs` prints sections without counts. In a large contract it's hard to see the size at a glance.
- **[#24](https://github.com/sorograft-labs/sorograft/issues/24) Move `inspect` rendering into the library** (enhancement). `inspect_text` lives in `src/main.rs`, so library users (the web app) can't reuse it.
- **[#25](https://github.com/sorograft-labs/sorograft/issues/25) Accept a `.wasm` read from stdin with `-`** (enhancement). `spec::load` only reads paths, so `stellar contract fetch ... | sorograft check - new.wasm` doesn't work.

### medium

- **[#17](https://github.com/sorograft-labs/sorograft/issues/17) Record which library a type comes from (`lib`)** (enhancement). `ScSpecUdtStructV0` and friends have a `lib` field naming the crate a type was imported from (e.g. a shared types crate). `from_entries` ignores it, so two types with the same name from different libs would collide.
- **[#18](https://github.com/sorograft-labs/sorograft/issues/18) Detect duplicate type names in one spec** (enhancement). `from_entries` inserts into `BTreeMap`s by name, so a second struct with the same name silently replaces the first.
- **[#26](https://github.com/sorograft-labs/sorograft/issues/26) Bound memory when reading untrusted wasm** (enhancement). `spec::load` reads the whole file and `parse_raw` uses `Limits::none()` inside soroban-spec. A malicious file could make sorograft allocate a lot (see SECURITY.md).

### high

- **[#21](https://github.com/sorograft-labs/sorograft/issues/21) Support wasm files with several `contractspecv0` sections** (enhancement). `soroban_spec::read::raw_from_wasm` returns the first `contractspecv0` section only. Tools that append spec entries (some post-processors) produce more than one, and sorograft misses the rest.

## Module 3 — Rules

Paths: `src/compare.rs, docs/rules.md` · label `module:rules`

### trivial

- **[#27](https://github.com/sorograft-labs/sorograft/issues/27) Treat `T` to `Val` argument changes as a warning, not breaking** (enhancement · good first issue). `function()` in `src/compare.rs` reports SG003 (breaking) for any argument type change. Widening to `Val` accepts every value the old type did.
- **[#28](https://github.com/sorograft-labs/sorograft/issues/28) Mention the `upgrade` rule when a function named like an upgrader disappears** (enhancement · good first issue). SG008 only matches a function named exactly `upgrade` (`UPGRADE` in `src/compare.rs`). `upgrade_contract` or `set_wasm` removals get a plain SG001.
- **[#31](https://github.com/sorograft-labs/sorograft/issues/31) Flag `Option<T>` to `T` field changes with a specific message** (enhancement). SG107 covers `T` to `Option<T>`. The reverse falls through to the generic SG104 message.
- **[#33](https://github.com/sorograft-labs/sorograft/issues/33) Report enum variants that changed from unit to tuple** (enhancement). `union()` reports SG112 for a payload change, but the message prints `()` vs `(u32)` oddly for unit variants.
- **[#35](https://github.com/sorograft-labs/sorograft/issues/35) Event data format change from `vec` to `map` explained separately** (enhancement). `event()` lumps a `data_format` change into SG303 with the field list. A format change alone deserves a clearer message.
- **[#37](https://github.com/sorograft-labs/sorograft/issues/37) Report function argument reorders explicitly** (enhancement). Swapping two arguments of different types gives two SG003 findings. Swapping two of the same type gives none, but silently changes meaning for every caller.
- **[#39](https://github.com/sorograft-labs/sorograft/issues/39) Note when a function becomes fallible (`T` to `Result<T, E>`)** (enhancement). SG005 reports a return type change from `T` to `Result<T, Error>`. On chain the return value is the same on success, and an error is a trap, which old callers already had to handle.
- **[#40](https://github.com/sorograft-labs/sorograft/issues/40) Check that the old `__constructor` arguments still make sense for new deployments** (enhancement). SG007 warns about constructor changes but does not say what changed.

### medium

- **[#29](https://github.com/sorograft-labs/sorograft/issues/29) Detect a type change inside a referenced type** (enhancement). If `Config.fee` stays `u32` but `Config.limits: Limits` keeps its name while `Limits` changes, the finding is reported on `Limits` only. Users reading `Config` findings don't see that `Config` is affected.
- **[#30](https://github.com/sorograft-labs/sorograft/issues/30) Only report storage-breaking type changes for types that can be stored** (enhancement). Every user-defined type is treated as stored (SG1xx). A type only used as a function argument is never in storage, so changing it breaks callers (an interface issue), not storage.
- **[#32](https://github.com/sorograft-labs/sorograft/issues/32) Recognise a renamed struct field with the same type as a likely rename** (enhancement). Renaming `fee` to `fee_bps` produces SG103 (removed) and SG102 (added). The user has to work out that it's a rename.
- **[#34](https://github.com/sorograft-labs/sorograft/issues/34) Warn when an error enum is renamed but codes stay** (enhancement). `errors()` compares by code across all error enums, so renaming `VaultError` to `Error` is silent. Generated bindings use the enum name.
- **[#38](https://github.com/sorograft-labs/sorograft/issues/38) Detect integer-enum values reused for a different case** (enhancement). When `Closed = 1` becomes `Done = 1`, `int_enum()` treats it as a rename (SG123, info). If the new case means something different, stored values silently change meaning.

### high

- **[#36](https://github.com/sorograft-labs/sorograft/issues/36) Severity profiles: `--profile library` vs `--profile app`** (enhancement). A contract used by many third parties (a token) should treat SG004 and SG201 strictly; a contract only called by its own frontend can relax them.

## Module 4 — Report

Paths: `src/report.rs` · label `module:report`

### trivial

- **[#41](https://github.com/sorograft-labs/sorograft/issues/41) Add a SARIF output format** (enhancement). GitHub code scanning shows SARIF results inline. `report.rs` has text, Markdown and JSON only.
- **[#42](https://github.com/sorograft-labs/sorograft/issues/42) Group text output by area** (enhancement · good first issue). `report::text` prints one flat table sorted by severity. Long reports are easier to read grouped by storage/interface/errors/events.
- **[#43](https://github.com/sorograft-labs/sorograft/issues/43) Escape backticks in Markdown subjects** (bug · good first issue). `report::markdown` wraps subjects in backticks and escapes `|`, but a subject containing a backtick breaks the code span.
- **[#44](https://github.com/sorograft-labs/sorograft/issues/44) Collapse info findings in Markdown** (enhancement). The Markdown report lists every info finding in the main table. In PR comments additions push the important rows down.
- **[#45](https://github.com/sorograft-labs/sorograft/issues/45) Add the soroban-sdk versions and file names to the JSON report** (enhancement). The JSON report (`report::json`) has the verdict and findings but not which files or SDK versions were compared.
- **[#47](https://github.com/sorograft-labs/sorograft/issues/47) Print a one-line summary on stderr for JSON output** (enhancement). With `-f json` a human running the command sees only JSON.
- **[#49](https://github.com/sorograft-labs/sorograft/issues/49) Pluralise counts properly in the verdict line** (enhancement). `summary()` in `src/report.rs` prints `1 warning(s)`.
- **[#51](https://github.com/sorograft-labs/sorograft/issues/51) Stable sort order documented and tested** (enhancement). `compare()` sorts by severity, area, subject, rule. Scripts that diff JSON reports depend on it, but it isn't documented.
- **[#52](https://github.com/sorograft-labs/sorograft/issues/52) Link rule ids in text output with OSC 8 hyperlinks** (enhancement). Terminals that support OSC 8 could make `SG102` clickable to its docs.

### medium

- **[#46](https://github.com/sorograft-labs/sorograft/issues/46) Suggest a fix for each breaking finding** (enhancement). `docs/rules.md` has a "What to do" for each rule, but the report doesn't.
- **[#48](https://github.com/sorograft-labs/sorograft/issues/48) JUnit XML output for CI dashboards** (enhancement). Many CI systems (GitLab, Jenkins) show JUnit XML test results natively.

### high

- **[#50](https://github.com/sorograft-labs/sorograft/issues/50) HTML report** (enhancement). Sharing a report with non-developers (auditors, product) means pasting Markdown.

## Module 5 — Inputs

Paths: `new: where builds come from` · label `module:inputs`

### trivial

- **[#57](https://github.com/sorograft-labs/sorograft/issues/57) Accept a base64 spec string as input** (enhancement · good first issue). Explorers and `stellar contract info interface --output xdr-base64` give a spec as base64, without the wasm.
- **[#59](https://github.com/sorograft-labs/sorograft/issues/59) Clear error when a contract ID is passed as a path** (enhancement). `sorograft check CABC... new.wasm` fails with `No such file or directory`.
- **[#61](https://github.com/sorograft-labs/sorograft/issues/61) Detect and unwrap a gzip-compressed wasm** (enhancement). Some release pipelines store `contract.wasm.gz`.
- **[#64](https://github.com/sorograft-labs/sorograft/issues/64) Document comparing two deployed contracts** (enhancement). Nothing tells users they can compare two live contracts (e.g. a token and its fork) using `stellar contract fetch` twice.

### medium

- **[#55](https://github.com/sorograft-labs/sorograft/issues/55) Build a contract at a git ref for comparison** (enhancement). Comparing against the last release means checking out the tag and building it by hand.
- **[#56](https://github.com/sorograft-labs/sorograft/issues/56) Accept a wasm hash and fetch it from the network** (enhancement). Upgrade proposals usually reference the new code by hash (it is installed before the upgrade call).
- **[#58](https://github.com/sorograft-labs/sorograft/issues/58) Accept the JSON from `stellar contract info interface --output json-formatted`** (enhancement). stellar-cli can print a contract's interface as JSON; teams may already store that.
- **[#60](https://github.com/sorograft-labs/sorograft/issues/60) Cache fetched wasm by hash** (enhancement). Repeated runs re-download the same deployed wasm (#53, #56).
- **[#62](https://github.com/sorograft-labs/sorograft/issues/62) Compare against the previous GitHub release asset** (enhancement). Projects that attach the wasm to GitHub releases could compare against the latest one automatically.
- **[#65](https://github.com/sorograft-labs/sorograft/issues/65) Read a contract built by Rust workspaces with several contracts** (enhancement). Once #55 exists, a workspace with several contracts needs a way to pick one.

### high

- **[#53](https://github.com/sorograft-labs/sorograft/issues/53) Fetch the deployed wasm by contract ID** (enhancement). Users run `stellar contract fetch` before every check (`docs/install.md`).
- **[#54](https://github.com/sorograft-labs/sorograft/issues/54) Read storage types from contract source** (enhancement). soroban-sdk shakes types no function uses out of the spec, so storage-only types like `DataKey` are invisible (`docs/limitations.md`). In `examples/vault-v2-breaking`, the `DataKey::Balance` change is missed.
- **[#63](https://github.com/sorograft-labs/sorograft/issues/63) Compare the deployed instance storage against the new types** (enhancement). Type checks say whether stored values *could* decode. With RPC access sorograft could read the contract's actual instance storage and try to decode each value with the new types.

## Module 6 — DX, CI & docs

Paths: `docs/, examples/, fixtures/, action.yml, .github/` · label `module:dx`

### trivial

- **[#66](https://github.com/sorograft-labs/sorograft/issues/66) Add an example with a tuple struct and an integer enum change** (enhancement · good first issue). The vault examples cover named structs, unions and errors, but no tuple struct, so SG102/SG104's tuple path is only unit-tested.
- **[#67](https://github.com/sorograft-labs/sorograft/issues/67) Add a `CODEOWNERS` file per module** (enhancement). Reviews aren't routed by module.
- **[#68](https://github.com/sorograft-labs/sorograft/issues/68) Publish the docs site to GitHub Pages** (enhancement). `docs.yml` builds the mdBook and deploys only when Pages is enabled.
- **[#70](https://github.com/sorograft-labs/sorograft/issues/70) Add a lychee link check for the docs** (enhancement · good first issue). Docs link to Stellar, OpenZeppelin and Drips pages that may move.
- **[#73](https://github.com/sorograft-labs/sorograft/issues/73) Add a PR comment mode to the action** (enhancement). The action writes to the job summary. Many teams want the report as a PR comment.
- **[#75](https://github.com/sorograft-labs/sorograft/issues/75) Add a devcontainer** (enhancement). New contributors set up Rust by hand.
- **[#77](https://github.com/sorograft-labs/sorograft/issues/77) Add a demo GIF/asciinema to the README** (enhancement). The README shows output as text only.
- **[#78](https://github.com/sorograft-labs/sorograft/issues/78) Pre-commit hook recipe** (enhancement). Teams want to block breaking upgrades locally before CI.

### medium

- **[#69](https://github.com/sorograft-labs/sorograft/issues/69) CI job that rebuilds the fixtures and checks they match** (enhancement). `fixtures/*.wasm` are committed binaries. Nothing checks they were built from `examples/`.
- **[#71](https://github.com/sorograft-labs/sorograft/issues/71) Release workflow with prebuilt binaries** (enhancement). Installing requires a Rust toolchain and a build (`docs/install.md`).
- **[#72](https://github.com/sorograft-labs/sorograft/issues/72) Make the action download a release binary instead of building** (enhancement). `action.yml` runs `cargo install --path`, which takes a minute or more per run.
- **[#74](https://github.com/sorograft-labs/sorograft/issues/74) Write a guide: safe upgrade patterns for Soroban storage** (enhancement). `docs/rules.md` says what breaks; nothing shows how to change storage safely.
- **[#76](https://github.com/sorograft-labs/sorograft/issues/76) Test matrix over soroban-sdk versions of the examples** (enhancement). Struct rules depend on the soroban-sdk version of the new build (29+ decodes leniently). The examples are all built with 30.1.0.
