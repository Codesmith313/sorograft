## Summary

<!-- What does this PR do, and why? -->

Closes #<!-- issue number; one "Closes" line per issue -->

## Module

<!-- core / spec / rules / report / inputs / dx. See CONTRIBUTING.md. -->

## Checklist

- [ ] I was assigned the issue above before starting
- [ ] Tests added or updated (`cargo test` passes)
- [ ] `cargo fmt --all` and `cargo clippy --all-targets -- -D warnings` are clean
- [ ] A new or changed rule is documented in `docs/rules.md` with an example
- [ ] `docs/` is updated if behaviour, flags or output changed
- [ ] `CHANGELOG.md` has an entry under `[Unreleased]` for user-facing changes
- [ ] Touches only the files the issue needs (no editor config, build scripts or unrelated files)
- [ ] No invented Soroban/Stellar behaviour: storage-encoding claims are checked against soroban-sdk or a test
