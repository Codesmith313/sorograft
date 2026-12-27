# Module: rules

**Code:** `src/compare.rs`. **Label:** `module:rules`

`compare(old, new)` returns a sorted `Vec<Finding>`. Each finding has a stable rule id, a `Severity` (breaking, warning, info), an `Area` (storage, interface, errors, events), a subject such as `Config.fee`, and a message that says what breaks and for whom.

The functions follow the areas: `functions`/`function`, `types` dispatching to `structure`, `union` and `int_enum`, then `errors` and `events`. A new rule needs:

1. a new id in the right range (SG0xx interface, SG1xx storage, SG2xx errors, SG3xx events);
2. a section in [rules.md](../rules.md) explaining the Soroban encoding behind it;
3. a unit test in `compare.rs`.

Claims about how soroban-sdk encodes or decodes a value must be checked against the soroban-sdk source or a test. That is what makes a rule trustworthy.
