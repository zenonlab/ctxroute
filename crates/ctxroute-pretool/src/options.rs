//! What a caller of the PreToolUse body declares (Node's `options` of `pretool-core.run`) and
//! the I/O it hands over, plus the store prefixes the body owns. Re-exported by `run`, so every
//! caller keeps naming them `ctxroute_pretool::run::*`.

use ctxroute_adapters::{Acc, Collect};
use ctxroute_budget::{Plan, Segment};
use ctxroute_category::Identity;
use ctxroute_journal::ErrorInfo;
use ctxroute_jsvalue::{JsStr, JsValue};
use ctxroute_store::resolve::Resolved;

pub const STORE_PREFIX: &str = "doc-seen-";
pub const COST_PREFIX: &str = "cost-";
pub const CATEGORY_PREFIX: &str = "category-";
pub const PLAN_PREFIX: &str = "plan-";
pub const TURN_PREFIX: &str = "turn-count-";
/// The wrap-up sensor's record: its last `observation.window` is the compaction wall, in tokens.
pub const WRAP_UP_PREFIX: &str = "wrap-up-";

/// The daemon's memo around the collection (Node's `options.collect`): handed the real
/// collection, it answers the invocation's accumulator, computed once.
pub type CollectMemo<'a> = &'a dyn Fn(&mut dyn FnMut() -> Result<Acc, ErrorInfo>) -> Result<Acc, ErrorInfo>;
/// The daemon's memo around the split (Node's `options.split`): `(segments, budgetMax, nbFrames)`.
pub type SplitMemo<'a> = &'a dyn Fn(&[Segment], f64, f64) -> Vec<Plan>;

/// What the caller declares (Node's `options`). `collect` and `split` are the daemon's memos;
/// absent, the real collection and split run, as in every hook process.
#[derive(Default)]
pub struct Options<'a> {
    pub collect: Option<CollectMemo<'a>>,
    pub split: Option<SplitMemo<'a>>,
    pub budget: Option<f64>,
    pub nb_frames: Option<f64>,
    pub frame: Option<f64>,
    pub invocation_id: Option<JsStr>,
    /// The tool's answer when deciding AFTER it (an object only).
    pub after: Option<JsValue>,
    pub identity: Option<Identity>,
    /// The invocations whose unserved segments this one may carry: `[{invocationId, served}]`.
    pub pending: Option<&'a dyn Fn() -> JsValue>,
    pub on_harvested: Option<&'a dyn Fn(&JsStr)>,
    /// The injection lock's bounds (Node's `withLock` override); absent = the defaults.
    pub lock: Option<ctxroute_lock::Options>,
    /// The harness's characters per token (`harness-profile.CHARS_PER_TOKEN`), handed by the
    /// shell like `identity`. Absent: the window is unknown and no share is read.
    pub chars_per_token: Option<f64>,
}

/// The process's I/O: paths, corpus reader, journal, the resolved store.
pub struct Io<'a, 'h> {
    pub collect: Collect<'a, 'h>,
    pub store: &'a Resolved<'a>,
}
