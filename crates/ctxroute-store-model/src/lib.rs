//! The state store's DECISIONS, with no I/O (port of `src/memory-store-pure.js` and
//! `src/state-eviction-pure.js`): the store registry, the bounded in-memory LRU and the disk
//! eviction plan. The I/O halves live in `ctxroute-store`.
#![forbid(unsafe_code)]

pub mod eviction;
pub mod memory;
pub mod stores;

pub use eviction::{Class, Entry, Options, Plan, age_bound, by_age_then_name, classify, plan_eviction};
pub use memory::{MAX_EPHEMERAL, MAX_EPHEMERAL_BYTES, MAX_SCOPES, PERSIST_EVERY, State, is_ephemeral, is_write_through, key, persist_tick, should_flush, weight_of};
pub use stores::{EPHEMERAL_PREFIX, Lock, STATE_STORES, Store, durable_prefixes};
