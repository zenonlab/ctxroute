//! Port of `src/hooks/mod-endpoint.js`: the URL the Claude Code mod POSTs each tool call to,
//! asked once per session by the plugin and never typed into it: `{"url": ...}` built from the
//! declared HTTP endpoint, the mod route and `?harness=<id>`.
//! WARNING: the harness is DECLARED (`--harness <id>`) and must have a `MOD_OUTPUT_BUDGET`
//! entry; an undeclared or unknown one prints NO URL and journals why, so the mod stays silent
//! and the frames keep serving. The same holds for an endpoint the config refuses.
//! WARNING: it never reads stdin; its stdout is read by the plugin, nothing else.

use ctxroute_jsops::to_js_string;
use ctxroute_journal::{ErrorInfo, Writer};
use ctxroute_jsvalue::{JsStr, JsValue, object, quote};
use ctxroute_paths::declared::Endpoint;
use ctxroute_paths::runtime::{Host, http_endpoint};
use ctxroute_profile::ROUTES;

const HOOK: &str = "mod-endpoint";

/// `modUrl(endpoint, harness)`; `Err` where `encodeURIComponent` throws (a lone surrogate).
pub fn mod_url(endpoint: &Endpoint, harness: &JsStr) -> Result<String, ErrorInfo> {
    let id = ctxroute_jstext::encode_uri_component(harness).map_err(|_| ErrorInfo { error: "URI malformed".into(), code: None, at: None })?;
    let port = to_js_string(&JsValue::Number(endpoint.port)).to_utf8_lossy();
    Ok(format!("http://{}:{port}{}?harness={}", endpoint.host.to_utf8_lossy(), ROUTES.r#mod, id.to_utf8_lossy()))
}

fn body(h: &Host) -> Result<Option<String>, ErrorInfo> {
    let budgets = ctxroute_jsops::prop(&ctxroute_profile::harness_profile_value(), &"MOD_OUTPUT_BUDGET".into());
    let JsValue::Object(table) = &budgets else { return Ok(None) };
    let Some(harness) = ctxroute_lib::declared_harness_id(&h.argv, table) else {
        let known: Vec<String> = table.iter().map(|(k, _)| k.to_utf8_lossy()).collect();
        return Err(ErrorInfo { error: format!("no known harness declared (--harness <id>, one of: {})", known.join(", ")), code: None, at: None });
    };
    let endpoint = http_endpoint(h).map_err(|error| ErrorInfo { error, code: None, at: None })?;
    let url = mod_url(&endpoint, &to_js_string(&harness))?;
    Ok(Some(quote(&object(vec![("url", JsValue::from(url.as_str()))]))))
}

/// The shell: the URL, or a journal line and nothing printed.
pub fn mod_endpoint(h: &Host, writer: &Writer, _data: &JsValue) -> Option<String> {
    body(h).unwrap_or_else(|e| {
        writer.hook_error(HOOK, &e);
        None
    })
}
