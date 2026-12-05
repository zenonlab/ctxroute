//! The rendezvous address and the bind decision against `src/kernel-endpoint.js` and
//! `src/kernel-bind.js`: the address for every platform, state directory spelling and length
//! (the macOS ladder: state dir, temp dir, `/tmp`, measured in BYTES), `os.tmpdir()` under its
//! own variables, and every branch of the bind over a scripted server.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io;

use ctxroute_endpoint::bind::{Rendezvous, bind};
use ctxroute_endpoint::{Options, endpoint, kernel_address, leaves_filesystem_entry, os_tmpdir};
use ctxroute_jsvalue::{JsStr, JsValue, object};
use ctxroute_oracle::testkit::Judge;
use ctxroute_paths::runtime::{self as rt, Host};

fn s(t: &str) -> JsValue {
    JsValue::from(t)
}

fn opt(v: &Option<String>) -> JsValue {
    v.as_deref().map_or(JsValue::Null, s)
}

fn none(_: &JsStr) -> Option<String> {
    None
}

fn no_dir(_: &JsStr) -> Option<bool> {
    None
}

const PROBES: [&str; 6] = ["win32", "linux", "darwin", "freebsd", "@ctxroute-abc", "\\\\.\\pipe\\x"];

#[test]
fn endpoint_equals_node() {
    let tmp = std::env::temp_dir().to_string_lossy().into_owned();
    let cwd = std::env::current_dir().unwrap().to_string_lossy().into_owned();
    let long = format!("{tmp}{}{}", std::path::MAIN_SEPARATOR, "d".repeat(90));
    let accented = format!("{tmp}{}{}", std::path::MAIN_SEPARATOR, "\u{e9}".repeat(40));
    let states = [tmp.clone(), tmp.to_uppercase().replace('\\', "/"), long.clone(), accented.clone()];
    let var_sets: Vec<Vec<(&str, String)>> = vec![
        vec![("TEMP", tmp.clone()), ("TMPDIR", tmp.clone())],
        vec![("TEMP", format!("{tmp}\\")), ("TMPDIR", format!("{tmp}/"))],
        vec![("TMP", long.clone()), ("SystemRoot", "C:\\Windows".into())],
        vec![("windir", "C:\\W".into())],
        vec![("TEMP", "C:\\".into()), ("TMP", "/".into())],
        vec![],
    ];
    let mut j = Judge::spawn();
    let mut cases = 0;
    for (vi, vars) in var_sets.iter().enumerate() {
        for state in &states {
            for platform in ["", "win32", "linux", "darwin", "freebsd"] {
                for (from_env, tmp_opt) in [(true, None), (false, None), (false, Some(long.clone())), (false, Some(tmp.clone()))] {
                    if vi > 0 && (platform == "win32" || platform == "linux") {
                        continue;
                    }
                    let mut env: BTreeMap<&str, String> = BTreeMap::new();
                    env.insert("CTXROUTE_CONFIG_PATH", format!("{tmp}{}ctxroute-endpoint-absent.json", std::path::MAIN_SEPARATOR));
                    env.insert(if cfg!(windows) { "USERPROFILE" } else { "HOME" }, tmp.clone());
                    if from_env {
                        env.insert("CTXROUTE_STATE_DIR", state.clone());
                    }
                    let all: BTreeMap<&str, String> = env.iter().map(|(k, v)| (*k, v.clone())).chain(vars.iter().cloned()).collect();
                    let env_fn = |n: &str| all.get(n).cloned();
                    let h = Host { env: &env_fn, argv: vec![s("node")], home: tmp.as_str().into(), root: cwd.as_str().into(), cwd: cwd.as_str().into(), platform: rt::node_platform().into(), read: &none, is_dir: &no_dir };
                    let o = Options { platform: Some(platform.to_string()), state_dir: (!from_env).then(|| JsStr::from(state.as_str())), tmpdir: tmp_opt.as_deref().map(JsStr::from) };
                    let address = endpoint(&h, &o).map_or_else(|e| object(vec![("error", s(&e))]), |a| s(&a));
                    let mine = object(vec![
                        ("address", address),
                        ("tmpdir", JsValue::String(os_tmpdir(&h))),
                        ("leaves", JsValue::Array(PROBES.iter().map(|p| JsValue::Bool(leaves_filesystem_entry(p))).collect())),
                        ("kernel", JsValue::Array(PROBES.iter().map(|p| s(&kernel_address(p))).collect())),
                    ]);
                    let mut opts = vec![("platform", s(platform))];
                    if !from_env {
                        opts.push(("stateDir", s(state)));
                    }
                    if let Some(t) = &tmp_opt {
                        opts.push(("tmpdir", s(t)));
                    }
                    let env_value = object(env.iter().map(|(k, v)| (*k, s(v))).collect());
                    let vars_value = object(vars.iter().map(|(k, v)| (*k, s(v))).collect());
                    let probes = JsValue::Array(PROBES.iter().map(|p| s(p)).collect());
                    j.check("kernel.endpoint", &format!("{platform} {state} vars#{vi}"), vec![env_value, vars_value, object(opts), probes], Ok(mine));
                    cases += 1;
                }
            }
        }
    }
    assert!(cases >= 100, "the endpoint grid shrank to {cases} cases");
}

#[test]
fn bind_equals_node() {
    // A listen failure travels as the kernel's own error (its message here is its code); an
    // unlink failure is named by its errno, "unknown" when it carries none.
    let listen_error = |c: &str| io::Error::new(if c == "EADDRINUSE" { io::ErrorKind::AddrInUse } else { io::ErrorKind::Other }, c.to_string());
    let unlink_error = |c: &str| match c {
        "ENOENT" => io::Error::from(io::ErrorKind::NotFound),
        "EPERM" => io::Error::from_raw_os_error(if cfg!(windows) { 5 } else { 1 }),
        _ => io::Error::other(c.to_string()),
    };
    let listens_grid: [&[Option<&str>]; 5] = [&[None], &[Some("EADDRINUSE"), None], &[Some("EADDRINUSE"), Some("EADDRINUSE")], &[Some("EACCES")], &[Some("EADDRINUSE"), Some("EACCES")]];
    let mut j = Judge::spawn();
    let mut branches = std::collections::BTreeSet::new();
    for platform in ["win32", "linux", "darwin", "freebsd"] {
        for address in ["@ctxroute-abc", "/tmp/ctxroute-abc.sock", "\\\\.\\pipe\\ctxroute-abc"] {
            for listens in listens_grid {
                for alive in [false, true] {
                    for unlink in [None, Some("ENOENT"), Some("EPERM"), Some("NOCODE")] {
                        let calls = RefCell::new(Vec::<JsValue>::new());
                        let queue = RefCell::new(listens.to_vec());
                        let mut listen = |p: &str| {
                            calls.borrow_mut().push(JsValue::Array(vec![s("listen"), s(p)]));
                            match queue.borrow_mut().remove(0) {
                                None => Ok(()),
                                Some(c) => Err(listen_error(c)),
                            }
                        };
                        let probe = |p: &str| {
                            calls.borrow_mut().push(JsValue::Array(vec![s("probe"), s(p)]));
                            alive
                        };
                        let unlink_fn = |p: &str| {
                            calls.borrow_mut().push(JsValue::Array(vec![s("unlink"), s(p)]));
                            unlink.map_or(Ok(()), |c| Err(unlink_error(c)))
                        };
                        let verdict = match bind(address, platform, &mut listen, &probe, &unlink_fn) {
                            Ok(()) => object(vec![("listening", JsValue::Bool(true))]),
                            Err(e) => {
                                let code = e.error.to_string();
                                let (rendezvous, unlink_code) = match &e.rendezvous {
                                    None => (JsValue::Null, s("absent")),
                                    Some(Rendezvous::OwnerAlive) => (s("owner-alive"), s("absent")),
                                    Some(Rendezvous::RebindFailed { unlink_code }) => (s("rebind-failed"), opt(unlink_code)),
                                };
                                branches.insert(rendezvous.as_str().map_or("none".to_string(), |r| r.to_utf8_lossy()));
                                object(vec![("error", s(&code)), ("rendezvous", rendezvous), ("unlinkCode", unlink_code)])
                            }
                        };
                        let mine = object(vec![("calls", JsValue::Array(calls.take())), ("verdict", verdict)]);
                        let listens_value = JsValue::Array(listens.iter().map(|c| c.map_or(JsValue::Null, s)).collect());
                        let unlink_value = unlink.map_or(JsValue::Null, s);
                        j.check("kernel.bind", &format!("{platform} {address} {listens:?} alive={alive} unlink={unlink:?}"), vec![s(platform), s(address), listens_value, JsValue::Bool(alive), unlink_value], Ok(mine));
                    }
                }
            }
        }
    }
    assert_eq!(branches.len(), 3, "a bind branch was never exercised: {branches:?}");
}
