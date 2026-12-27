# GitHub Action

```yaml
jobs:
  upgrade-safety:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - run: stellar contract build   # or however you build
      - uses: sorograft-labs/sorograft@main
        with:
          old: releases/v1.wasm
          new: target/wasm32v1-none/release/my_contract.wasm
```

| Input | Required | Default | Meaning |
|---|---|---|---|
| `old` | yes | | The wasm deployed today |
| `new` | yes | | The wasm this change builds |
| `deny-warnings` | no | `false` | Also fail on warnings |

| Output | Meaning |
|---|---|
| `verdict` | `compatible`, `needs-attention` or `breaking` |

The action builds sorograft from source (`cargo install`), so the runner needs a Rust toolchain; GitHub's Ubuntu runners have one. It writes the Markdown report to the job summary and fails the step on a breaking change.

Pin the action to a commit SHA rather than `@main` once releases are tagged.
