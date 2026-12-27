# Limitations

sorograft reads the contract spec that soroban-sdk embeds in the wasm. What the spec does not record, sorograft cannot see.

## Storage-only types are invisible

soroban-sdk 30 removes ("shakes") spec entries for types that no function signature, event or error refers to, and the `export` option that used to keep them has been removed. A `DataKey` enum used only as a storage key is the typical case.

In the vault example, `DataKey::Balance(Address)` becomes `Balance(Address, u32)` in the breaking build. That moves every balance to a different key, and sorograft cannot report it.

**Workaround today:** make sure every type you store appears in at least one function's arguments or return type (a read-only getter is enough).
**Planned:** reading types from the contract's source as well (`module:inputs`).

## Storage layout is not the whole story

sorograft checks that the *types* still decode. It does not know which storage keys hold which types, or whether new code reads a key the old code never wrote. Those need a migration review either way.

## The `upgrade` function name

SG008 looks for a function named `upgrade`, the convention of OpenZeppelin's `Upgradeable` and the Stellar examples. A contract with a differently named upgrade entry point gets a plain SG001 instead.

## Generic types

The spec records concrete types only, so it has no generic parameters to compare.
