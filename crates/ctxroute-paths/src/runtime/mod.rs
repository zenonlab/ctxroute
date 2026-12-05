//! Every runtime address, resolved at CALL time (port of `src/paths.js`). Precedence for the
//! three declarable directories: `CTXROUTE_*_DIR` > the config key > the code-derived default;
//! the config itself: `CTXROUTE_CONFIG_PATH` > `--ctxroute-config` > the OS-conventional file IF
//! IT EXISTS > `<root>/ctxroute-config.json`.
//! WARNING: everything the process knows (environment, arguments, home, working directory, the
//! install root, the disk) comes through `Host`: resolving lazily from it is what lets a parent
//! isolate a child in a tmpdir with environment variables, and lets a test prove the precedence.
//! An UNREADABLE config is an ABSENT config (fail-open); a READABLE one that declares nonsense
//! is a named refusal.

mod roots;
mod steering;

pub use roots::*;
pub use steering::*;

use ctxroute_jsops::prop;
use ctxroute_jsvalue::{JsStr, JsValue, parse};

use crate::declared::{self, Endpoint};
use crate::{absolute, nodepath};

/// What the running process knows. `Host::system()` reads the real one.
pub struct Host<'a> {
    pub env: &'a dyn Fn(&str) -> Option<String>,
    pub argv: Vec<JsValue>,
    pub home: JsStr,
    pub root: JsStr,
    pub cwd: JsStr,
    pub platform: JsStr,
    /// `fs.readFileSync(p, 'utf8')`, or `None` where Node would throw.
    pub read: &'a dyn Fn(&JsStr) -> Option<String>,
    /// `fs.statSync(p).isDirectory()`, or `None` where Node would throw.
    pub is_dir: &'a dyn Fn(&JsStr) -> Option<bool>,
}

impl Host<'_> {
    /// `process.env[name]` as Node's `||` reads it: unset and empty are both absent.
    pub fn var(&self, name: &str) -> Option<JsStr> {
        (self.env)(name).filter(|v| !v.is_empty()).map(|v| JsStr::from(v.as_str()))
    }

    fn var_value(&self, name: &str) -> JsValue {
        (self.env)(name).map_or(JsValue::Undefined, |v| JsValue::from(v.as_str()))
    }

    /// `path.join` with the rule of this host's platform.
    pub fn join(&self, parts: &[&JsStr]) -> JsStr {
        if self.win32() { nodepath::win32_join(parts) } else { nodepath::posix_join(parts) }
    }

    /// `path.resolve` with this host's working directory (and per-drive cwds on win32).
    pub fn resolve(&self, parts: &[&JsStr]) -> JsStr {
        if self.win32() {
            let drive = |d: &JsStr| self.var(&format!("={}", d.to_utf8_lossy().to_uppercase()));
            nodepath::win32_resolve(parts, &self.cwd, &drive)
        } else {
            nodepath::posix_resolve(parts, &self.cwd)
        }
    }

    pub fn is_absolute(&self, p: &JsStr) -> bool {
        if self.win32() { absolute::win32(p) } else { absolute::posix(p) }
    }

    fn win32(&self) -> bool {
        self.platform == JsStr::from("win32")
    }
}

fn system_env(name: &str) -> Option<String> {
    std::env::var(name).ok()
}

fn system_read(p: &JsStr) -> Option<String> {
    std::fs::read(p.to_utf8_lossy()).ok().map(|b| String::from_utf8_lossy(&b).into_owned())
}

fn system_is_dir(p: &JsStr) -> Option<bool> {
    std::fs::metadata(p.to_utf8_lossy()).ok().map(|m| m.is_dir())
}

/// `process.platform` for this build.
pub fn node_platform() -> &'static str {
    match std::env::consts::OS {
        "windows" => "win32",
        "macos" => "darwin",
        "solaris" | "illumos" => "sunos",
        other => other,
    }
}

impl Host<'static> {
    /// The real process. The install root is MEASURED from the running binary
    /// (`<root>/bin/ctxroute`), never typed (decision D28); unknown is a named refusal.
    pub fn system() -> Result<Host<'static>, String> {
        let exe = std::env::current_exe().map_err(|e| format!("ctxroute REFUSED: the running binary's own path is unknown ({e}), so the install root cannot be measured."))?;
        let root = exe.parent().and_then(|bin| bin.parent()).ok_or_else(|| format!("ctxroute REFUSED: the binary {} has no install root above its folder.", exe.display()))?;
        let home_var = if cfg!(windows) { "USERPROFILE" } else { "HOME" };
        let home = std::env::var(home_var).map_err(|_| format!("ctxroute REFUSED: {home_var} is not set, so the home directory is unknown."))?;
        let cwd = std::env::current_dir().map_err(|e| format!("ctxroute REFUSED: the working directory is unknown ({e})."))?;
        Ok(Host {
            env: &system_env,
            argv: std::env::args_os().map(|a| JsValue::from(a.to_string_lossy().as_ref())).collect(),
            home: JsStr::from(home.as_str()),
            root: JsStr::from(root.to_string_lossy().as_ref()),
            cwd: JsStr::from(cwd.to_string_lossy().as_ref()),
            platform: JsStr::from(node_platform()),
            read: &system_read,
            is_dir: &system_is_dir,
        })
    }
}
fn s(t: &str) -> JsStr {
    JsStr::from(t)
}

pub fn conventional_config_path(h: &Host) -> Result<JsStr, String> {
    let env = ctxroute_jsvalue::object(["APPDATA", "XDG_CONFIG_HOME"].iter().map(|n| (*n, h.var_value(n))).collect());
    let parts = declared::conventional_config_parts(&JsValue::String(h.platform.clone()), &env, &JsValue::String(h.home.clone()), &|p| h.is_absolute(p))?;
    Ok(h.join(&parts.iter().collect::<Vec<_>>()))
}

pub fn config_path(h: &Host) -> Result<JsStr, String> {
    if let Some(over) = h.var("CTXROUTE_CONFIG_PATH") {
        return Ok(over);
    }
    if let Some(arg) = declared::config_path_argument(&JsValue::Array(h.argv.clone()), &|p| h.is_absolute(p))? {
        return Ok(arg);
    }
    let conventional = conventional_config_path(h)?;
    if (h.is_dir)(&conventional).is_some() {
        return Ok(conventional);
    }
    Ok(h.join(&[&h.root, &s("ctxroute-config.json")]))
}

/// `raw[key]` of the config, or undefined when it cannot be read or parsed (fail-open).
pub fn configured_value(h: &Host, key: &str) -> JsValue {
    let Ok(path) = config_path(h) else { return JsValue::Undefined };
    let Some(text) = (h.read)(&path) else { return JsValue::Undefined };
    match parse(&JsStr::from(text.as_str())) {
        Ok(raw @ (JsValue::Object(_) | JsValue::Array(_))) => prop(&raw, &s(key)),
        _ => JsValue::Undefined,
    }
}

fn declarable_dir(h: &Host, key: &str, env_name: &str, default_dir: JsStr) -> Result<JsStr, String> {
    let dir = declared::resolve_declared_dir(&h.var_value(env_name), &|| configured_value(h, key), &JsValue::String(default_dir), &JsValue::from(key), &|p| h.is_absolute(p))?;
    let text = dir.as_str().cloned().unwrap_or_default();
    Ok(h.resolve(&[&text]))
}

pub fn http_endpoint(h: &Host) -> Result<Endpoint, String> {
    declared::resolve_declared_http(&|| configured_value(h, declared::HTTP_KEY), &h.var_value(declared::HTTP_PORT_ENV))
}

pub fn http_listen_endpoints(h: &Host) -> Result<Vec<(JsStr, f64)>, String> {
    Ok(declared::listen_endpoints(&http_endpoint(h)?))
}

fn http_group(h: &Host) -> Option<JsValue> {
    let v = configured_value(h, declared::HTTP_KEY);
    matches!(v, JsValue::Object(_)).then_some(v)
}

/// `http.workers`, or `None` (Node's null) when absent.
pub fn http_workers(h: &Host) -> Option<JsValue> {
    http_group(h).map(|g| g.field("workers").clone()).filter(|w| !matches!(w, JsValue::Undefined))
}

/// `(http.lifecycle, http.idleSeconds)`, each undefined when absent.
pub fn http_lifecycle(h: &Host) -> (JsValue, JsValue) {
    http_group(h).map_or((JsValue::Undefined, JsValue::Undefined), |g| (g.field("lifecycle").clone(), g.field("idleSeconds").clone()))
}

pub fn docs_dir(h: &Host) -> Result<JsStr, String> {
    declarable_dir(h, declared::DOCS_DIR_KEY, "CTXROUTE_DOCS_DIR", h.join(&[&h.root, &s("docs"), &s("mcp")]))
}

pub fn state_dir(h: &Host) -> Result<JsStr, String> {
    declarable_dir(h, declared::STATE_DIR_KEY, "CTXROUTE_STATE_DIR", h.join(&[&h.root, &s("state")]))
}

pub fn session_docs_dir(h: &Host) -> Result<JsStr, String> {
    declarable_dir(h, declared::SESSION_DOCS_DIR_KEY, "CTXROUTE_SESSIONDOCS_DIR", h.join(&[&h.root, &s("docs"), &s("session")]))
}
