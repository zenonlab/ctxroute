//! Port of `service/declare-http-address.js`: declares `http.host` in the configuration ONCE,
//! and ONLY when the configuration is silent: an operator who already chose an address is never
//! overruled.
//! WARNING: same guards as the wiring generator: a timestamped backup whose path is PRINTED, an
//! atomic write, a re-read that must parse and carry the address, the backup RESTORED otherwise.

use ctxroute_jsops::truthy;
use ctxroute_jsvalue::{Indent, JsObject, JsStr, JsValue, parse, stringify};
use ctxroute_paths::runtime::{Host, config_path};

use crate::fsmsg;

/// `{ ...v }`: an object's own entries, an array's or a string's indices, nothing for the rest.
fn spread(v: &JsValue) -> JsObject {
    let mut out = JsObject::new();
    match v {
        JsValue::Object(o) => o.iter().for_each(|(k, x)| out.insert(k.clone(), x.clone())),
        JsValue::Array(a) => a.iter().enumerate().for_each(|(i, x)| out.insert(JsStr::from(i.to_string().as_str()), x.clone())),
        JsValue::String(s) => s.units().iter().enumerate().for_each(|(i, u)| out.insert(JsStr::from(i.to_string().as_str()), JsValue::String(JsStr::from_units(vec![*u])))),
        _ => {}
    }
    out
}

pub fn run(h: &Host, args: &[String], stdout: &mut String) -> Result<(), String> {
    let address = JsStr::from(args.first().map(String::as_str).unwrap_or(""));
    if args.is_empty() || address.trim().is_empty() {
        return Err("no address was given. Usage: node service/declare-http-address.js <address>".into());
    }
    let path = config_path(h)?.to_utf8_lossy();
    let Ok(raw) = fsmsg::read_text(&path) else {
        return Err(format!("the configuration was not found at {path}. Create it first \u{2014} this script declares an address INTO a configuration, it never invents one."));
    };
    let Ok(config) = parse(&JsStr::from(raw.as_str())) else {
        return Err(format!("{path} is not valid JSON. Refusing to rewrite a file this script cannot read: a half-understood configuration is how a whole fleet loses its injection in silence."));
    };
    let http = config.field("http");
    if truthy(&config) && truthy(http) {
        if let Some(declared) = http.field("host").as_str().filter(|d| !d.is_empty()) {
            stdout.push_str(&format!("already declared: http.host = {} (left untouched)\n", declared.to_utf8_lossy()));
            return Ok(());
        }
    }
    if matches!(config, JsValue::Null) {
        // `config.http` on null: Node's TypeError, caught and printed as the refusal.
        return Err("Cannot read properties of null (reading 'http')".into());
    }
    let wanted = address.trim();
    let mut inner = spread(if truthy(http) { http } else { &JsValue::Undefined });
    inner.insert(JsStr::from("host"), JsValue::String(wanted.clone()));
    let mut next = spread(&config);
    next.insert(JsStr::from("http"), JsValue::Object(inner));
    let stamp: String = fsmsg::iso_now().chars().map(|c| if c == ':' || c == '.' { '-' } else { c }).collect();
    let backup = format!("{path}.before-address-{stamp}.json");
    fsmsg::copy(&path, &backup)?;
    stdout.push_str(&format!("backup: {backup}\n"));
    let dir = std::path::Path::new(&path).parent().map(|d| d.to_path_buf()).unwrap_or_default();
    let tmp = dir.join(format!(".ctxroute-address-{}.tmp", std::process::id())).to_string_lossy().into_owned();
    let text = stringify(&JsValue::Object(next), Indent::Spaces(2)).unwrap_or_default();
    fsmsg::write(&tmp, &format!("{text}\n"))?;
    fsmsg::rename(&tmp, &path)?;
    let reread = fsmsg::read_text(&path).ok().and_then(|t| parse(&JsStr::from(t.as_str())).ok());
    let host = reread.as_ref().map(|r| r.field("http")).filter(|h| truthy(h)).map(|h| h.field("host"));
    match host.and_then(|h| h.as_str()) {
        Some(h) if *h == wanted && truthy(reread.as_ref().unwrap_or(&JsValue::Null)) => {
            stdout.push_str(&format!("declared: http.host = {} in {path}\n", h.to_utf8_lossy()));
            Ok(())
        }
        _ => {
            fsmsg::copy(&backup, &path)?;
            Err(format!("the configuration did not read back as written \u{2014} the backup has been RESTORED from {backup}."))
        }
    }
}
