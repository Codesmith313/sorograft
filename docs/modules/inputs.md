# Module: inputs

**Code:** none yet (today both builds are file paths, read in `spec::load`). **Label:** `module:inputs`

This module is where sorograft learns to get the builds itself, instead of being handed two files:

- a contract ID plus a network, fetching the deployed wasm over Stellar RPC (what `stellar contract fetch` does);
- a git ref, building the contract at that commit;
- the contract's Rust source, to see storage-only types that soroban-sdk shakes out of the spec (see [limitations](../limitations.md)).

The issues in this module are the larger ones; see [ISSUES.md](https://github.com/sorograft-labs/sorograft/blob/main/ISSUES.md#module-5--inputs).
