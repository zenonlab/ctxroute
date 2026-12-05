//! The source registry and the collection (ports of `src/source-adapters.js` and
//! `src/collect-core.js`): THE extension point. Adding a source = one pure module in
//! ctxroute-sources + one variant HERE; the gateway, the gate, the stores never move.
//! Contract of an adapter: `collect` reads ITS corpus and fills the accumulator (`matched` in
//! injection order, `decls` the frontmatter the gate resolves, `bodies` without frontmatter,
//! `labels` the `[source: ...]` tag, `owner` its id, `meta` free for its message); `message`
//! is its badge ('' = none). A docId is unique across sources ('docs/...', 'mcp/...',
//! 'skill/...').
//! WARNING: ZERO decision in the collection: it lays down CANDIDATES, the gate decides. The gate
//! and `explain` collect through THIS code, so a practical filter here would give them two
//! realities. The ORDER of `ADAPTERS` is meaningful: concatenation order, and `Tool` reuses what
//! `File` parsed (dedup: file wins).

#![forbid(unsafe_code)]

mod file;
mod mcp;
mod skill;
mod tool;

use ctxroute_corpus::Corpus;
use ctxroute_journal::{ErrorInfo, Writer};
use ctxroute_jsvalue::{JsObject, JsStr, JsValue, object};
use ctxroute_paths::runtime::Host;

/// The accumulator at the registry's contract.
#[derive(Default, Clone, Debug)]
pub struct Acc {
    pub matched: Vec<JsStr>,
    pub decls: JsObject,
    pub bodies: JsObject,
    pub labels: JsObject,
    pub owner: JsObject,
    pub meta: JsObject,
}

impl Acc {
    /// The accumulator as Node's object, for whoever reads it as data (differentials, explain).
    pub fn to_value(&self) -> JsValue {
        object(vec![
            ("matched", JsValue::texts(&self.matched)),
            ("decls", JsValue::Object(self.decls.clone())),
            ("bodies", JsValue::Object(self.bodies.clone())),
            ("labels", JsValue::Object(self.labels.clone())),
            ("owner", JsValue::Object(self.owner.clone())),
            ("meta", JsValue::Object(self.meta.clone())),
        ])
    }

    /// The accumulator back from Node's object (the daemon's per-invocation memo stores values).
    pub fn from_value(v: &JsValue) -> Acc {
        let obj = |k: &str| match v.field(k) {
            JsValue::Object(o) => o.clone(),
            _ => JsObject::new(),
        };
        Acc {
            matched: v.field("matched").items().iter().filter_map(|x| x.as_str().cloned()).collect(),
            decls: obj("decls"),
            bodies: obj("bodies"),
            labels: obj("labels"),
            owner: obj("owner"),
            meta: obj("meta"),
        }
    }

    fn claim(&mut self, doc: &JsStr, id: &str, label: JsStr) {
        self.labels.insert(doc.clone(), JsValue::String(label));
        self.owner.insert(doc.clone(), JsValue::from(id));
        self.matched.push(doc.clone());
    }
}

/// The sources, in concatenation order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    File,
    Tool,
    Mcp,
    Skill,
}

pub const ADAPTERS: [Source; 4] = [Source::File, Source::Tool, Source::Mcp, Source::Skill];

/// What a collection reads through: the host's paths, the corpus reader (cached in the daemon
/// only) and the journal a surviving failure is said in.
pub struct Collect<'a, 'h> {
    pub host: &'a Host<'h>,
    pub corpus: &'a mut Corpus,
    pub writer: &'a Writer<'h>,
}

/// What a badge may read (Node's `ctx`).
pub struct MessageCtx<'a> {
    pub full_doc: JsValue,
    pub config: JsValue,
    pub emitted: JsValue,
    pub acc: &'a Acc,
}

impl Source {
    pub fn id(self) -> &'static str {
        match self {
            Source::File => "file",
            Source::Tool => "tool",
            Source::Mcp => "mcp",
            Source::Skill => "skill",
        }
    }

    /// Fills `acc`; an `Err` is a failure the source does not survive locally (only the file
    /// source: an unreadable corpus is a total failure, swallowed by the gateway's fail-open).
    pub fn collect(self, cx: &mut Collect, config: &JsValue, payload: &JsValue, acc: &mut Acc) -> Result<(), ErrorInfo> {
        match self {
            Source::File => file::collect(cx, config, payload, acc),
            Source::Tool => tool::collect(cx, payload, acc),
            Source::Mcp => mcp::collect(cx, config, payload, acc),
            Source::Skill => {
                skill::collect(cx, config, payload, acc);
                Ok(())
            }
        }
    }

    /// The source's badge. `Err` where Node throws: a badge that reads `showNotification` on a
    /// `null` or absent config (a config file holding `null`); the caller's fail-open decides.
    pub fn message(self, injected: &[JsStr], ctx: &MessageCtx) -> Result<JsStr, ErrorInfo> {
        if self != Source::File {
            if let JsValue::Null | JsValue::Undefined = ctx.config {
                let what = if ctx.config == JsValue::Null { "null" } else { "undefined" };
                return Err(failure(format!("Cannot read properties of {what} (reading 'showNotification')")));
            }
        }
        Ok(match self {
            // The file badge IGNORES showNotification (protect-files parity); the tool badge
            // honours it. Inherited, intentional, documented asymmetry.
            Source::File => file::message(injected, ctx),
            Source::Tool if ctxroute_lib::should_show_notification(&ctx.config) => file::message(injected, ctx),
            Source::Tool => JsStr::from(""),
            Source::Mcp => mcp::message(injected, ctx),
            Source::Skill => skill::message(injected, ctx),
        })
    }
}

/// `loadConfig()`: the user config, `{}` when absent, unreadable or not JSON (fail-open: the
/// framework stays active without a config).
pub fn load_config(h: &Host) -> JsValue {
    let empty = || JsValue::Object(JsObject::new());
    let Ok(file) = ctxroute_paths::runtime::config_path(h) else { return empty() };
    std::fs::read(file.to_utf8_lossy()).ok().and_then(|b| ctxroute_jsvalue::parse(&JsStr::from(String::from_utf8_lossy(&b).as_ref())).ok()).unwrap_or_else(empty)
}

/// `collectAll(config, payload)`: every source, in registry order.
/// Node's `collect-core.volumeWatched(config)`: is a volume word (`cost`/`gap`/`tiers`) declared
/// ANYWHERE: the config (global keys, `defaults`, skill entries), a doc of the file corpus (valid
/// or not), a doc of the WHOLE MCP corpus (not only this action's candidates). It arms the count.
/// The checks run in Node's order and stop at the first that answers.
/// WARNING: AN ABSENT ROOT HOLDS NO DOC, SO IT ARMS NOTHING (D118). The Node oracle (7502d00)
/// throws there instead, and since this runs at EVERY action and at every session start, an
/// install without `docs/mcp/` lost ALL its injections. NEVER read a root that does not exist.
pub fn volume_watched(cx: &mut Collect, config: &JsValue) -> Result<bool, ErrorInfo> {
    if ctxroute_cost::watched(config, &[]) || file::volume_watched(cx)? {
        return Ok(true);
    }
    let dir = ctxroute_paths::runtime::docs_dir(cx.host).map_err(|error| ErrorInfo { error, code: None, at: None })?.to_utf8_lossy();
    if !root_exists(cx, &dir) {
        return Ok(false);
    }
    let watched = cx.corpus.read_derived(&dir, "mcp/", &corpus_declares_volume).map_err(|e| ErrorInfo::from_io(&e, "scandir", &dir))?;
    Ok(*watched)
}

/// Is `dir` a directory? Asked of the host (the disk in production), never assumed.
pub(crate) fn root_exists(cx: &Collect, dir: &str) -> bool {
    (cx.host.is_dir)(&JsStr::from(dir)) == Some(true)
}

/// Does a doc of a `[{doc, text}]` corpus declare a volume word?
pub(crate) fn corpus_declares_volume(corpus: &JsValue) -> bool {
    corpus.items().iter().any(|d| {
        let text = ctxroute_jsops::prop(d, &"text".into());
        ctxroute_cost::doc_declares_volume(&text, || JsValue::Object(ctxroute_frontmatter::parse(&text).data))
    })
}

pub fn collect_all(cx: &mut Collect, config: &JsValue, payload: &JsValue) -> Result<Acc, ErrorInfo> {
    let mut acc = Acc::default();
    for a in ADAPTERS {
        a.collect(cx, config, payload, &mut acc)?;
    }
    Ok(acc)
}

/// A failure as Node's `catch (err)` hands it to `log.hookError`.
pub(crate) fn failure(message: String) -> ErrorInfo {
    ErrorInfo { error: message, code: None, at: None }
}
