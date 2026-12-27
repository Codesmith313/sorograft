# Security policy

## Reporting a vulnerability

Please report security problems privately through [GitHub private vulnerability reporting](https://github.com/sorograft-labs/sorograft/security/advisories/new), not in a public issue.

sorograft reads untrusted wasm files. It parses their custom sections and never executes them. A wasm that makes sorograft crash, hang, allocate without bound, or read or write files other than the ones named on the command line is a vulnerability: please report it.

**A false "compatible" verdict** (sorograft says an upgrade is safe and it breaks a deployed contract) is not a security vulnerability in sorograft itself, but it can cost users funds. Report it as a bug with both wasm files and we'll treat it as top priority.

## Supply-chain safety for contributors

Open-source Stellar repositories have been targeted by malicious pull requests that hide code in editor tasks or build scripts. This repository defends against that from day one:

- **Every PR runs the malware guard** (`.github/workflows/malware-guard.yml`, which reads files and executes nothing). It fails a PR that adds `.vscode/tasks.json` or auto-run editor settings, a `build.rs`, `.cargo/config.toml`, files named like fonts or images that contain text, symlinks pointing out of the repository, binaries outside `fixtures/`, or code hidden behind long runs of whitespace.
- **Keep PRs to the files the issue needs.** A PR that touches unrelated files, especially editor config, build scripts or dependency sources, will be closed.
- **New dependencies come from crates.io** under their usual names. A `git =` or `path =` dependency outside this repository is not accepted.
- **Protect yourself.** Don't open a repository in VS Code or Cursor with automatic tasks allowed until you trust it (`"task.allowAutomaticTasks": "off"`). Read `build.rs` files and proc-macro crates before you run `cargo build` on code you did not write.

`cargo audit` runs weekly and on every dependency change (`.github/workflows/security.yml`).
