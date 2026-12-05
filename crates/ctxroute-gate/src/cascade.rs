//! THE single resolution point of every cascaded setting: entry > `defaults.{source}` > global
//! (when the setting has one) > framework. A source POSES, the gate RESOLVES (one place, or two
//! resolutions diverge in silence).

use ctxroute_frontmatter::{REGISTRY, take_setting};
use ctxroute_jsops::{includes, prop, prop_value, to_js_string, truthy};
use ctxroute_jsvalue::{JsObject, JsStr, JsValue};

/// `(config && config.defaults && source ? defaults[source] : null) || {}`.
pub fn defaults_of(config: &JsValue, source: &JsValue) -> JsValue {
    let d = if truthy(config) { prop(config, &"defaults".into()) } else { config.clone() };
    let v = if truthy(&d) && truthy(source) { prop_value(&d, source) } else { JsValue::Null };
    if truthy(&v) { v } else { JsValue::Object(JsObject::new()) }
}

/// The value of setting `name` for one doc (`decl` = what its source posed).
pub fn resolve_setting(name: &str, config: &JsValue, decl: &JsValue, source: &JsValue) -> JsValue {
    let s = REGISTRY.iter().find(|s| s.name == name).expect("a registered setting");
    let key = JsStr::from(name);
    if truthy(decl) {
        let from_entry = take_setting(name, &prop(decl, &key));
        if !matches!(from_entry, JsValue::Undefined) {
            return from_entry;
        }
    }
    let from_category = take_setting(name, &prop(&defaults_of(config, source), &key));
    if !matches!(from_category, JsValue::Undefined) {
        return from_category;
    }
    let source_text = to_js_string(source).to_utf8_lossy();
    if let Some(global) = s.global.and_then(|g| g(&source_text))
        && truthy(config)
    {
        let from_global = take_setting(name, &prop(config, &JsStr::from(global)));
        if !matches!(from_global, JsValue::Undefined) {
            return from_global;
        }
    }
    let framework = s.framework.iter().find(|(src, _)| *src == source_text && !src.is_empty()).or_else(|| s.framework.iter().find(|(src, _)| src.is_empty()));
    framework.map_or(JsValue::Undefined, |(_, v)| v.value())
}

const FILTER_MODES: [&str; 3] = ["none", "whitelist", "blacklist"];

/// The target filter of a source: its category's when it names a valid mode, else the global.
pub fn filter_of(config: &JsValue, source: &JsValue) -> (JsValue, JsValue) {
    let cat = defaults_of(config, source);
    let mode = prop(&cat, &"filterMode".into());
    if includes(&FILTER_MODES.map(JsValue::from), &mode) {
        return (mode, prop(&cat, &"filterList".into()));
    }
    let field = |k: &str| if truthy(config) { prop(config, &k.into()) } else { config.clone() };
    (field("filterMode"), field("filterList"))
}

/// Is this tool a target the doc's filter excludes?
pub fn excluded_targets_for(config: &JsValue, source: &JsValue, tool: &JsValue) -> bool {
    let (mode, list) = filter_of(config, source);
    ctxroute_lib::target_excluded(&mode, &list, tool)
}

/// Is a doc kept out of this context by its `category` (`facts` = the caller's context)?
pub fn category_excluded(config: &JsValue, decl: &JsValue, source: &JsValue, facts: &JsValue) -> bool {
    category_excluded_by(config, decl, source, &ctxroute_category::facts_of(facts))
}

/// `category_excluded` over facts already built (`category-pure.contextFacts`).
pub fn category_excluded_by(config: &JsValue, decl: &JsValue, source: &JsValue, facts: &ctxroute_category::Facts) -> bool {
    !ctxroute_category::admits(&groups(&resolve_setting("category", config, decl, source)), Some(facts))
}

/// The groups of a resolved `category` value (`[[...], ...]`; anything else is no group).
pub fn groups(v: &JsValue) -> Vec<Vec<JsStr>> {
    v.items().iter().map(|g| g.items().iter().map(to_js_string).collect()).collect()
}
