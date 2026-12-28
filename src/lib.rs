//! sorograft: catch breaking Soroban contract upgrades before they ship.
//!
//! An upgrade swaps a contract's code but keeps its storage, its address and
//! everyone who calls it. sorograft reads the contract spec embedded in two
//! wasm builds, the one deployed and the one about to replace it, and reports
//! every change that would break stored data, existing callers, error
//! handling or event consumers.
//!
//! ```no_run
//! let old = sorograft::spec::load("v1.wasm".as_ref())?;
//! let new = sorograft::spec::load("v2.wasm".as_ref())?;
//! let findings = sorograft::compare::compare(&old, &new);
//! println!("{}", sorograft::report::text(&findings, true));
//! # Ok::<(), sorograft::spec::SpecError>(())
//! ```

pub mod compare;
pub mod inspect;
pub mod model;
pub mod report;
pub mod spec;
