# Module: report

**Code:** `src/report.rs`. **Label:** `module:report`

`Verdict::of(findings)` reduces findings to `compatible`, `needs-attention` or `breaking`. `text`, `markdown` and `json` render the findings. The JSON shape carries a `format_version` and must stay backwards compatible within a version. The Markdown links every rule id to its section in `docs/rules.md`.
