//! The MCP source: the repository's `docs/mcp/` corpus, read ONLY on an `mcp__` tool (zero I/O
//! added on Read/Edit/Bash). LOCAL fail-open: an unreadable MCP corpus is said in the journal
//! and never silences the file docs. The doc's frontmatter POSES its cadence; the gate resolves.

use ctxroute_jsops::prop;
use ctxroute_jsvalue::{JsStr, JsValue, object};

use crate::{Acc, Collect, MessageCtx, failure};

pub(crate) fn collect(cx: &mut Collect, config: &JsValue, payload: &JsValue, acc: &mut Acc) -> Result<(), ctxroute_journal::ErrorInfo> {
    let tool = prop(payload, &"toolName".into());
    let Some(name) = tool.as_str() else {
        // Node calls `payload.toolName.startsWith` OUTSIDE its try: a non-string throws out of
        // the collection. The shells always hand a string; the refusal is kept, never guessed.
        return Err(failure("TypeError: payload.toolName is not a string".to_string()));
    };
    if !name.to_utf8_lossy().starts_with("mcp__") {
        return Ok(());
    }
    if let Err(e) = gather(cx, config, payload, acc) {
        cx.writer.hook_error("source-mcp", &e);
    }
    Ok(())
}

fn gather(cx: &mut Collect, config: &JsValue, payload: &JsValue, acc: &mut Acc) -> Result<(), ctxroute_journal::ErrorInfo> {
    let candidates = ctxroute_sources::mcp::matching_docs(config, payload);
    if candidates.is_empty() {
        return Ok(());
    }
    // Node reads `config.servers` once the server name is safe (there is then at least the
    // server candidate): a `null` or absent config throws there, and this catch says it.
    if let JsValue::Null | JsValue::Undefined = config {
        let what = if *config == JsValue::Null { "null" } else { "undefined" };
        return Err(failure(format!("Cannot read properties of {what} (reading 'servers')")));
    }
    let dir = ctxroute_paths::runtime::docs_dir(cx.host).map_err(failure)?.to_utf8_lossy();
    let corpus = cx.corpus.read_corpus(&dir, "mcp/").map_err(|e| ctxroute_journal::ErrorInfo::from_io(&e, "scandir", &dir))?;
    let by_id: Vec<(JsValue, JsValue)> = corpus.items().iter().map(|d| (prop(d, &"doc".into()), prop(d, &"text".into()))).collect();
    for c in candidates {
        // The LAST entry of a duplicated id wins, as Node's `new Map(...)`; an absent doc is silence.
        let Some((_, text)) = by_id.iter().rev().find(|(id, _)| id.as_str() == Some(&c.doc)) else { continue };
        let p = ctxroute_frontmatter::parse(text);
        if p.body.is_blank() {
            continue;
        }
        acc.bodies.insert(c.doc.clone(), JsValue::String(p.body));
        acc.decls.insert(c.doc.clone(), JsValue::Object(ctxroute_sources::decl_for(&JsValue::Object(p.data))));
        let server = c.server.clone().map_or(JsValue::Null, JsValue::String);
        let meta = object(vec![("doc", JsValue::String(c.doc.clone())), ("sourceLabel", JsValue::String(c.source_label.clone())), ("level", JsValue::from(c.level)), ("server", server)]);
        acc.meta.insert(c.doc.clone(), meta);
        acc.claim(&c.doc, "mcp", c.source_label);
    }
    Ok(())
}

/// '[ctxroute] server(+levels)', honouring showNotification.
pub(crate) fn message(injected: &[JsStr], ctx: &MessageCtx) -> JsStr {
    if !ctxroute_lib::should_show_notification(&ctx.config) {
        return JsStr::from("");
    }
    let meta = |d: &JsStr, k: &str| ctx.acc.meta.get(d).map_or(JsValue::Undefined, |m| prop(m, &k.into()));
    let server = injected.first().map_or(JsValue::Undefined, |d| meta(d, "server"));
    let levels = JsValue::Array(injected.iter().map(|d| meta(d, "level")).collect());
    ctxroute_lib::format_system_message(&server, &levels)
}
