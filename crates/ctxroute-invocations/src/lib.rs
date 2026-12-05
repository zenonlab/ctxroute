//! The daemon's per-invocation tables, with no I/O (port of the seven `*-scope-pure`,
//! `frame-sequencer-pure`, `delivery-notice-pure`, `carryover-pure` and
//! `invocation-snapshot-pure` modules). Every table is an LRU bounded at the moment it grows.
#![forbid(unsafe_code)]

pub mod carryover;
pub mod collect;
pub mod freshness;
mod guard;
pub mod notice;
pub mod sequencer;
pub mod snapshot;
pub mod split;

pub use carryover::{Carried, Carryover, unserved};
pub use collect::CollectScope;
pub use freshness::Freshness;
pub use notice::{DeliveryNotice, Notices, Pending, message_for};
pub use sequencer::Sequencer;
pub use snapshot::{Tables, adopt, decode, encode};
pub use split::{SplitScope, canonical, signature};
