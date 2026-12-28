# Troubleshooting

**`error: X has no contract spec: contract spec not found`**
The file has no `contractspecv0` section. Either it is not a Soroban contract, or it was built without soroban-sdk (or post-processed by a tool that strips custom sections). Build it with `stellar contract build`.

**`error: reading X: No such file or directory`**
The path is wrong. Paths are relative to the current directory.

If you passed a contract ID (`C...`), sorograft says so and shows the command to fetch its wasm: `stellar contract fetch --id C... --network <network> -o deployed.wasm`. You can also pipe it in: `stellar contract fetch --id C... | sorograft check - new.wasm`.

**A change I made is not reported.**
Run `sorograft inspect` on both files. If the type is missing from the output, soroban-sdk shook it out of the spec because no function, event or error uses it. See [limitations](limitations.md).

**sorograft says a field addition is breaking, but I use soroban-sdk 30.**
The verdict depends on the SDK that built the *new* wasm. Check the first line of `sorograft inspect new.wasm`. Only `Option` fields are safe to add, even on 29+.

**The deployed contract was built with a much older SDK.**
That's fine. sorograft compares interfaces, and storage decoding is done by the new code, so the new build's SDK version is the one that matters.

**Exit code 1 in CI, but the report shows only warnings.**
You passed `--deny-warnings` (or `deny-warnings: true` to the action).
