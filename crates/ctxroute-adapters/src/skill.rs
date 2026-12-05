//! The SKILL source: the config's `skills` registry, the file matcher reused. Injects the skill
//! BODY read live from the harness store (a mechanically guaranteed injection, never a pointer
//! hoping the agent obeys); the pointer only when the file is unreadable or empty. The body is
//! read through the corpus reader, the one the kernel can invalidate in the daemon. LOCAL
//! fail-open: a failure is said and never silences the other sources.

use ctxroute_jsops::{prop, truthy};
use ctxroute_jsvalue::{JsObject, JsStr, JsValue, object};

use crate::{Acc, Collect, MessageCtx};

pub(crate) fn collect(cx: &mut Collect, config: &JsValue, payload: &JsValue, acc: &mut Acc) {
    let skills = if truthy(config) { prop(config, &"skills".into()) } else { JsValue::Undefined };
    let skills = if truthy(&skills) { skills } else { JsValue::Object(JsObject::new()) };
    let dir = ctxroute_paths::runtime::skills_dir(cx.host);
    for doc in ctxroute_sources::skill::matching_skills(config, payload) {
        let name = ctxroute_sources::skill::skill_name_from_doc(&JsValue::String(doc.clone()));
        let file = cx.host.join(&[&dir, &JsStr::from(format!("{}.md", name.to_utf8_lossy()).as_str())]);
        let body = cx.corpus.read_doc(&file.to_utf8_lossy()).ok().map(|t| ctxroute_frontmatter::parse(&JsValue::from(t.as_str())).body);
        let body = body.filter(|b| !b.is_blank()).unwrap_or_else(|| ctxroute_sources::skill::pointer_body(&name));
        acc.bodies.insert(doc.clone(), JsValue::String(body));
        acc.decls.insert(doc.clone(), JsValue::Object(ctxroute_sources::decl_for(&prop(&skills, &name))));
        acc.meta.insert(doc.clone(), object(vec![("name", JsValue::String(name))]));
        acc.claim(&doc, "skill", doc.clone());
    }
}

/// 'U+1F9E9 skill: a, b', honouring showNotification.
pub(crate) fn message(injected: &[JsStr], ctx: &MessageCtx) -> JsStr {
    if !ctxroute_lib::should_show_notification(&ctx.config) {
        return JsStr::from("");
    }
    let names: Vec<String> = injected.iter().map(|d| ctx.acc.meta.get(d).map_or_else(|| "undefined".to_string(), |m| ctxroute_jsops::to_js_string(&prop(m, &"name".into())).to_utf8_lossy())).collect();
    JsStr::from(format!("\u{1f9e9} skill: {}", names.join(", ")).as_str())
}
