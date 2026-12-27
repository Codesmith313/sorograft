# Module: dx

**Paths:** `docs/`, `examples/`, `fixtures/`, `action.yml`, `.github/`. **Label:** `module:dx`

- `examples/vault-v1`, `vault-v2-safe` and `vault-v2-breaking` are real Soroban contracts. Build each with `stellar contract build` in its directory.
- `fixtures/*.wasm` are their committed builds. The tests and the action dogfood job use them, so contributors don't need stellar-cli. After changing an example, rebuild it and copy the wasm over the fixture.
- `action.yml` is a composite GitHub Action; CI runs it on the fixtures (the safe pair must pass, the breaking pair must fail).
- `docs/` is an mdBook (`book.toml`), built on every PR by `.github/workflows/docs.yml`.
- `.github/scripts/malware-guard.sh` runs on every PR; see SECURITY.md.
