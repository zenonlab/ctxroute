//! THE registry of per-scope state stores (port of `memoryStorePure.stateStores()`): one line per
//! store, its key prefix, the lock class that guards it and whether it survives on disk. Lock
//! routing, the PreCompact purge and the disk eviction all DERIVE from this table.
//! WARNING: a new store is ONE line here; a prefix written anywhere else is a store nothing
//! purges, locks or evicts.

/// The lock class guarding a store.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lock {
    Doc,
    Turn,
}

impl Lock {
    pub fn name(self) -> &'static str {
        match self {
            Lock::Doc => "doc",
            Lock::Turn => "turn",
        }
    }
}

/// One store: its key prefix, its lock, whether it is durable (written through to disk).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Store {
    pub prefix: &'static str,
    pub lock: Lock,
    pub durable: bool,
}

/// The prefix of the only EPHEMERAL store (per-invocation plans, never written to disk).
pub const EPHEMERAL_PREFIX: &str = "plan-";

/// Every store, in the registry order Node declares them.
pub const STATE_STORES: [Store; 9] = [
    Store { prefix: "doc-seen-", lock: Lock::Doc, durable: true },
    Store { prefix: "ctxroute-seen-", lock: Lock::Doc, durable: true },
    Store { prefix: "turn-count-", lock: Lock::Turn, durable: true },
    Store { prefix: EPHEMERAL_PREFIX, lock: Lock::Doc, durable: false },
    Store { prefix: "remainder-", lock: Lock::Doc, durable: true },
    Store { prefix: "category-", lock: Lock::Doc, durable: true },
    Store { prefix: "wrap-up-", lock: Lock::Turn, durable: true },
    Store { prefix: "touched-", lock: Lock::Turn, durable: true },
    Store { prefix: "cost-", lock: Lock::Doc, durable: true },
];

/// The prefixes of the durable stores, in registry order.
pub fn durable_prefixes() -> Vec<&'static str> {
    STATE_STORES.iter().filter(|s| s.durable).map(|s| s.prefix).collect()
}
