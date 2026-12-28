# Configuration

sorograft has no configuration file yet; everything is a flag.

## `sorograft check <old> <new>`

Either path can be `-` to read that build from standard input:

```sh
stellar contract fetch --id CABC... --network testnet | sorograft check - target/wasm32v1-none/release/my_contract.wasm
```

| Flag | Default | Meaning |
|---|---|---|
| `-f, --format <text\|markdown\|json\|sarif\|junit>` | `text` | Output format |
| `--deny-warnings` | off | Exit 1 on warnings too |
| `--all` | off | Show info findings (additions) in text output |
| `--allow <RULES>` | none | Expected findings, e.g. `--allow SG004,SG301`, or for one subject only, `--allow SG001:legacy_mint` (the subject exactly as the report prints it). They're still listed, marked *(allowed)*, but don't count toward the verdict or exit code. Repeatable; unknown ids exit 2. |

## `sorograft inspect <wasm>`

Prints what sorograft reads from one wasm: the soroban-sdk version, functions, types, error enums and events. Use `-f json` for the same as JSON.

## `sorograft explain <rule>`

Prints the documentation of one rule from [rules.md](rules.md), e.g. `sorograft explain SG102`. It's built into the binary, so it works offline.

## `sorograft completions <shell>`

Prints a completion script for `bash`, `zsh`, `fish`, `powershell` or `elvish`. See [install](install.md#shell-completions).

## Exit codes

| Code | Meaning |
|---|---|
| 0 | Compatible, or only warnings without `--deny-warnings` |
| 1 | Breaking changes, or warnings with `--deny-warnings` |
| 2 | Bad input: a file is missing or is not a Soroban contract |

## Output formats

- **text**: a line saying which soroban-sdk built each side, then a table for the terminal, followed by the verdict. Info findings are hidden unless you pass `--all`. In a terminal, severities are coloured. Set `NO_COLOR=1` to turn colour off; piped output is never coloured.
- **markdown**: a heading with the verdict, the soroban-sdk line, and a table linking each rule to [rules.md](rules.md). Info findings are folded into a collapsed `<details>` block below it. Made for `$GITHUB_STEP_SUMMARY` and PR comments.
- **sarif**: SARIF 2.1.0 for [GitHub code scanning](https://docs.github.com/en/code-security/code-scanning/integrating-with-code-scanning/uploading-a-sarif-file-to-github). Breaking findings are errors, warnings are warnings, info are notes. There is no source line to point at, so every result points at the new wasm. Allowed findings carry an external suppression.
- **junit**: JUnit XML for GitLab, Jenkins and other CI dashboards. One test case per area (storage, interface, errors, events); breaking findings fail their area, everything else goes in `system-out`.
- **json**: for scripts. The shape is stable within `format_version`:

```json
{
  "format_version": 1,
  "old": { "path": "deployed.wasm", "sdk_version": "22.0.7#211569aa…" },
  "new": { "path": "target/wasm32v1-none/release/vault.wasm", "sdk_version": "30.1.0#1a4c2e0f…" },
  "verdict": "breaking",
  "breaking": 7,
  "warnings": 1,
  "info": 0,
  "allowed": 0,
  "findings": [
    { "rule": "SG102", "severity": "breaking", "area": "storage", "subject": "Config.cap", "message": "..." }
  ]
}
```

`old` and `new` name each build's path as given (`-` for standard input) and its soroban-sdk version (`null` when the wasm doesn't record it). Findings are always in the same order: severity (breaking, then warning, then info), then area (storage, interface, errors, events), then subject, rule id and message. Two runs over the same builds give byte-identical reports, so you can diff them.

`verdict` is one of `compatible`, `needs-attention` or `breaking`. `allowed` (and `"allowed": true` on a finding) appears only when `--allow` matched something; allowed findings are not in the other counts.
