//! Where the data, the listening address and the config file are, as DECLARED (port of
//! `src/declared-paths-pure.js`). Pure: the environment, the config readers (lazy thunks, read
//! only when nothing above them wins), the platform and `isAbsolute` are all injected.
//! WARNING: a relative, empty, duplicated or otherwise invalid declaration is a NAMED REFUSAL
//! naming the key (or flag) AND the value, NEVER a quiet fallback: the fallback IS the defect,
//! since the operator would believe their data lives where they wrote it.

use ctxroute_jsops::{is_integer, to_number};
use ctxroute_jsvalue::{JsStr, JsValue, quote};

pub const STATE_DIR_KEY: &str = "stateDir";
pub const DOCS_DIR_KEY: &str = "docsDir";
pub const SESSION_DOCS_DIR_KEY: &str = "sessionDocsDir";
pub const HTTP_KEY: &str = "http";
pub const HTTP_PORT_ENV: &str = "CTXROUTE_HTTP_PORT";
pub const DEFAULT_HTTP_HOST: &str = "127.0.0.1";
pub const DEFAULT_HTTP_PORT: f64 = 8787.0;
pub const MAX_LISTENERS: f64 = 256.0;
pub const DEFAULT_LISTENERS: f64 = 4.0;
pub const CONFIG_FLAG: &str = "--ctxroute-config";
pub const APP_DIR_NAME: &str = "ctxroute";
pub const CONFIG_FILE_NAME: &str = "ctxroute-config.json";
const HOME_SUBJECT: &str = "the home directory reported by the operating system";
const BIND_ALL: [&str; 4] = ["0.0.0.0", "::", "::0", "0:0:0:0:0:0:0:0"];

pub type IsAbsolute<'a> = &'a dyn Fn(&JsStr) -> bool;

fn refuse_endpoint(source: &str, value: &JsValue, requirement: &str) -> String {
    format!(
        "ctxroute REFUSED: \"{source}\" does not declare a usable listening address \u{2014} received {}. {requirement} Nothing is resolved at all: the daemon BINDS this address and the harness wiring POSTs to it, so guessing here would wire the fleet where nobody listens \u{2014} a refused connection is instant and SILENT on that lane, which has NO fallback. Fix \"{source}\", or remove it to keep the default address.",
        quote(value)
    )
}

fn is_port(n: &JsValue) -> bool {
    is_integer(n) && n.as_f64().is_some_and(|p| (1.0..=65535.0).contains(&p))
}

/// `/^(\d{1,3})\.(\d{1,3})\.(\d{1,3})\.(\d{1,3})$/` then the private and loopback ranges.
fn is_public_ipv4(host: &JsStr) -> bool {
    let text = host.to_utf8_lossy();
    if host.units().iter().any(|u| *u > 127) {
        return false;
    }
    let parts: Vec<&str> = text.split('.').collect();
    if parts.len() != 4 || parts.iter().any(|p| p.is_empty() || p.len() > 3 || !p.bytes().all(|b| b.is_ascii_digit())) {
        return false;
    }
    let o: Vec<u32> = parts.iter().map(|p| p.parse().unwrap_or(0)).collect();
    if o.iter().any(|x| *x > 255) {
        return false;
    }
    !(o[0] == 127 || o[0] == 10 || (o[0] == 172 && (16..=31).contains(&o[1])) || (o[0] == 192 && o[1] == 168) || (o[0] == 169 && o[1] == 254))
}

fn is_public_ipv6(host: &JsStr) -> bool {
    let starts = |p: &str| host.starts_with(&p.into());
    host.includes(&":".into()) && *host != JsStr::from("::1") && !["fe8", "fe9", "fea", "feb", "fc", "fd"].iter().any(|p| starts(p))
}

fn host_of(declared: &JsValue) -> Result<JsStr, String> {
    let source = format!("{HTTP_KEY}.host");
    let host = match declared {
        JsValue::Undefined | JsValue::Null => return Ok(DEFAULT_HTTP_HOST.into()),
        JsValue::String(t) if !t.is_empty() => t,
        _ => return Err(refuse_endpoint(&source, declared, "It must be a non-empty string.")),
    };
    let lower = host.to_lower_case();
    let exposure = "It must stay reachable from THIS MACHINE ONLY: a wildcard bind and a globally routable address both publish a daemon that has NO authentication, so `/emit`, `/purge` and `/turn` \u{2014} and with them the whole fleet's private knowledge \u{2014} would answer anyone who can open a socket. Loopback, private (RFC 1918) and link-local addresses are accepted.";
    if BIND_ALL.iter().any(|b| lower == JsStr::from(*b)) {
        return Err(refuse_endpoint(&source, declared, &format!("It is a WILDCARD: it listens on EVERY interface of this machine. {exposure}")));
    }
    if is_public_ipv4(&lower) || is_public_ipv6(&lower) {
        return Err(refuse_endpoint(&source, declared, &format!("It is GLOBALLY ROUTABLE: it is reachable from beyond this machine. {exposure}")));
    }
    Ok(host.clone())
}

fn port_of(env_port: &JsValue, declared: &JsValue) -> Result<f64, String> {
    if let Some(text) = env_port.as_str().filter(|t| !t.is_empty()) {
        let n = JsValue::Number(to_number(&JsValue::String(text.clone())));
        if !is_port(&n) {
            return Err(refuse_endpoint(HTTP_PORT_ENV, env_port, "It must be an integer in 1..65535."));
        }
        return Ok(n.as_f64().unwrap_or(0.0));
    }
    match declared {
        JsValue::Undefined | JsValue::Null => Ok(DEFAULT_HTTP_PORT),
        d if is_port(d) => Ok(d.as_f64().unwrap_or(0.0)),
        d => Err(refuse_endpoint(&format!("{HTTP_KEY}.port"), d, "It must be an integer in 1..65535.")),
    }
}

fn listeners_of(declared: &JsValue) -> Result<f64, String> {
    match declared {
        JsValue::Undefined | JsValue::Null => Ok(DEFAULT_LISTENERS),
        d if is_integer(d) && d.as_f64().is_some_and(|n| (1.0..=MAX_LISTENERS).contains(&n)) => Ok(d.as_f64().unwrap_or(0.0)),
        d => Err(refuse_endpoint(&format!("{HTTP_KEY}.listeners"), d, &format!("It must be an integer in 1..{MAX_LISTENERS}."))),
    }
}

/// The resolved listening address.
#[derive(Clone, Debug, PartialEq)]
pub struct Endpoint {
    pub host: JsStr,
    pub port: f64,
    /// `None` when the endpoint was not resolved here (one socket).
    pub listeners: Option<f64>,
}

/// `resolveDeclaredHttp({ readConfiguredHttp, envPort })`: host, then port, then listeners.
pub fn resolve_declared_http(read_configured_http: &dyn Fn() -> JsValue, env_port: &JsValue) -> Result<Endpoint, String> {
    let declared = read_configured_http();
    if !matches!(declared, JsValue::Undefined | JsValue::Null | JsValue::Object(_)) {
        return Err(refuse_endpoint(HTTP_KEY, &declared, "It must be an object carrying `host` and `port`."));
    }
    Ok(Endpoint { host: host_of(declared.field("host"))?, port: port_of(env_port, declared.field("port"))?, listeners: Some(listeners_of(declared.field("listeners"))?) })
}

/// One `{ host, port + i }` per listener (`listeners` absent = one).
pub fn listen_endpoints(endpoint: &Endpoint) -> Vec<(JsStr, f64)> {
    let n = endpoint.listeners.unwrap_or(1.0);
    let mut out = Vec::new();
    let mut i = 0.0;
    while i < n {
        out.push((endpoint.host.clone(), endpoint.port + i));
        i += 1.0;
    }
    out
}

fn refuse(config_key: &JsValue, value: &JsValue, why: &str) -> String {
    let key = ctxroute_jsops::to_js_string(config_key).to_utf8_lossy();
    format!(
        "ctxroute REFUSED: the config key \"{key}\" is {why} \u{2014} received {}. It must be an ABSOLUTE path. A relative one would be resolved against a working directory this framework does not control (a hook is spawned by the harness, from wherever the agent happens to stand), so two callers would silently address two different directories. Nothing is resolved at all: fix \"{key}\", or remove the key to keep the default directory derived from the code.",
        quote(value)
    )
}

/// `resolveDeclaredDir`: the env var, else the config key (absolute), else the default.
pub fn resolve_declared_dir(env_dir: &JsValue, read_configured_dir: &dyn Fn() -> JsValue, default_dir: &JsValue, config_key: &JsValue, is_absolute: IsAbsolute) -> Result<JsValue, String> {
    if env_dir.as_str().is_some_and(|t| !t.is_empty()) {
        return Ok(env_dir.clone());
    }
    let declared = read_configured_dir();
    match &declared {
        JsValue::Undefined | JsValue::Null => Ok(default_dir.clone()),
        JsValue::String(t) if !t.is_empty() => {
            if is_absolute(t) { Ok(declared.clone()) } else { Err(refuse(config_key, &declared, "a RELATIVE path")) }
        }
        _ => Err(refuse(config_key, &declared, "not a non-empty string")),
    }
}

fn refuse_argument(value: &JsValue, why: &str) -> String {
    format!(
        "ctxroute REFUSED: the launch argument \"{CONFIG_FLAG}\" is {why} \u{2014} received {}. It must be followed by ONE ABSOLUTE path to a config file. A relative one would be resolved against a working directory this framework does not control (a hook is spawned by the harness, from wherever the agent happens to stand), so two callers would silently read two different configs. Nothing is resolved at all: fix the argument, or remove \"{CONFIG_FLAG}\" to keep the config file that sits next to the code.",
        quote(value)
    )
}

/// `configPathArgument({ argv, isAbsolute })`: the one absolute path after the flag, or none.
pub fn config_path_argument(argv: &JsValue, is_absolute: IsAbsolute) -> Result<Option<JsStr>, String> {
    let Some(list) = argv.as_array() else { return Ok(None) };
    let flag = JsValue::from(CONFIG_FLAG);
    let hits: Vec<usize> = list.iter().enumerate().filter(|(_, a)| ctxroute_jsops::strict_equals(a, &flag)).map(|(i, _)| i).collect();
    let Some(&i) = hits.first() else { return Ok(None) };
    if hits.len() > 1 {
        return Err(refuse_argument(&flag, "declared MORE THAN ONCE"));
    }
    let next = list.get(i + 1).cloned().unwrap_or(JsValue::Undefined);
    match &next {
        JsValue::String(t) if !t.is_empty() => {
            if t.starts_with(&"-".into()) {
                Err(refuse_argument(&next, "followed by another FLAG instead of an address"))
            } else if !is_absolute(t) {
                Err(refuse_argument(&next, "a RELATIVE path"))
            } else {
                Ok(Some(t.clone()))
            }
        }
        _ => Err(refuse_argument(&next, "followed by no address at all")),
    }
}

fn refuse_conventional(subject: &str, value: &JsValue, why: &str) -> String {
    format!(
        "ctxroute REFUSED: {subject} is {why} \u{2014} received {}. The OS-conventional per-user configuration file is addressed from it, so a value this framework cannot honour is NEVER replaced by a guess \u{2014} it would read a configuration out of a directory nobody named, and look healthy doing it. Nothing is resolved at all: correct it, or leave it unset to keep the location this platform documents.",
        quote(value)
    )
}

fn config_root_from_env(env: &JsValue, name: &str, is_absolute: IsAbsolute) -> Result<Option<JsStr>, String> {
    let raw = env.field(name);
    match raw.as_str().filter(|t| !t.is_empty()) {
        None => Ok(None),
        Some(t) if is_absolute(t) => Ok(Some(t.clone())),
        Some(_) => Err(refuse_conventional(&format!("the environment variable \"{name}\""), raw, "a RELATIVE path")),
    }
}

fn home_root(home: &JsValue, is_absolute: IsAbsolute) -> Result<JsStr, String> {
    match home.as_str().filter(|t| !t.is_empty()) {
        None => Err(refuse_conventional(HOME_SUBJECT, home, "not a non-empty string")),
        Some(t) if is_absolute(t) => Ok(t.clone()),
        Some(_) => Err(refuse_conventional(HOME_SUBJECT, home, "a RELATIVE path")),
    }
}

/// The SEGMENTS of the OS-conventional per-user config file (the separator is the caller's).
pub fn conventional_config_parts(platform: &JsValue, env: &JsValue, home: &JsValue, is_absolute: IsAbsolute) -> Result<Vec<JsStr>, String> {
    let on = |p: &str| platform.as_str().is_some_and(|t| *t == JsStr::from(p));
    let tail = |root: JsStr, mid: &[&str]| {
        let mut out = vec![root];
        out.extend(mid.iter().chain([APP_DIR_NAME, CONFIG_FILE_NAME].iter()).map(|s| JsStr::from(*s)));
        out
    };
    if on("win32") {
        if let Some(app_data) = config_root_from_env(env, "APPDATA", is_absolute)? {
            return Ok(tail(app_data, &[]));
        }
        return Ok(tail(home_root(home, is_absolute)?, &["AppData", "Roaming"]));
    }
    if on("darwin") {
        return Ok(tail(home_root(home, is_absolute)?, &["Library", "Application Support"]));
    }
    if let Some(xdg) = config_root_from_env(env, "XDG_CONFIG_HOME", is_absolute)? {
        return Ok(tail(xdg, &[]));
    }
    Ok(tail(home_root(home, is_absolute)?, &[".config"]))
}
