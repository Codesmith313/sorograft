# Module: spec

**Code:** `src/spec.rs`, `src/model.rs`. **Label:** `module:spec`

`spec::load` reads the wasm and gets the spec entries with `soroban_spec::read::from_wasm`, which reads the `contractspecv0` custom section. `spec::meta` reads `contractmetav0`; it is used for the `rssdkver` key, the soroban-sdk version.

`spec::from_entries` turns the XDR `ScSpecEntry` values into `model::Interface`: maps of functions, structs, unions (enums with data), integer enums, error enums and events, keyed by name. Types become their Rust-like rendering via `spec::render` (`Option<Vec<Address>>`), and two types are equal when they render the same. `Val` (any value) renders as `Val`; see the note under [SG003](../rules.md#sg003) on what widening to it means.

`Interface::lenient_struct_decode` answers "does this build ignore extra struct keys?", which the rules need. It is true for soroban-sdk 29 and later.
