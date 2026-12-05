//! The per-scope state on disk and in the daemon's memory: the durable disk store
//! (`src/session-store.js`), the daemon's memory store (`src/memory-store.js`), the one place a
//! backend becomes a store-and-lock pair (`src/store-resolve.js`), the turn increment
//! (`src/turn-core.js`) and the sweep that bounds `state/` (`src/state-eviction.js`). Every
//! decision lives in `ctxroute-store-model`; this crate only touches the disk.
#![forbid(unsafe_code)]

pub mod disk;
pub mod eviction;
pub mod memory;
pub mod resolve;
pub mod turn;
