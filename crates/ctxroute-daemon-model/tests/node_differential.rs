//! The daemon's decisions equal Node's pure modules over grids of valid and invalid inputs:
//! lifecycle (mode, idle window, verdicts, supervisor probe, notice), accept queue, HTTP/2
//! preface, serving pool and stale-code verdict. Each function has an anti-vacuity floor: a
//! minimum number of DISTINCT answers Node gave, so a grid that collapses to one case goes red.
//! Declared out of the grid: `workers: -0` (Node answers size -0, Rust 0; both mean no pool).

use ctxroute_daemon_model::{lifecycle as lc, listen, pool, stale};
use ctxroute_jsvalue::JsValue;
use ctxroute_oracle::testkit::{Judge, case};
use ctxroute_jsvalue::object;

fn s(t: &str) -> JsValue {
    JsValue::from(t)
}

fn n(x: f64) -> JsValue {
    JsValue::Number(x)
}

fn opt_s(t: Option<String>) -> JsValue {
    t.map_or(JsValue::Null, |t| s(&t))
}

fn strs(list: &[String]) -> JsValue {
    JsValue::Array(list.iter().map(|t| s(t)).collect())
}

fn command(c: Option<(&str, Vec<String>)>) -> JsValue {
    c.map_or(JsValue::Null, |(file, args)| object(vec![("file", s(file)), ("args", strs(&args))]))
}

/// This suite's call shape over the shared differential harness.
struct Calls(Judge);

impl Calls {
    fn check(&mut self, module: &str, name: &str, args: Vec<JsValue>, mine: JsValue) {
        let mut call = vec![s(module), s(name)];
        call.extend(args);
        self.0.check("daemon.fn", name, call, Ok(mine));
    }

    fn floor(&self, name: &str, min: usize) {
        self.0.floor(name, min);
    }
}

fn judge() -> Calls {
    Calls(Judge::spawn())
}
const PLATFORMS: [&str; 4] = ["win32", "linux", "darwin", ""];

#[test]
fn lifecycle_equals_node() {
    let mut j = judge();
    for d in ["~", "null", "\"auto\"", "\"on-demand\"", "\"login\"", "\"Auto\"", "\"\"", "5", "true", "{}"] {
        for p in PLATFORMS {
            let m = lc::resolve_mode(&case(d), p, "10.0.26300");
            let mine = object(vec![("mode", s(&m.mode)), ("reason", s(&m.reason)), ("refusal", opt_s(m.refusal))]);
            j.check("lifecycle", "resolveMode", vec![case(d), object(vec![("platform", s(p)), ("osVersion", s("10.0.26300"))])], mine);
        }
    }
    j.floor("resolveMode", 6);
    for d in ["~", "null", "1", "1800", "86400", "86401", "0", "-1", "1.5", "\"60\"", "true", "1e21", "-0"] {
        let (ms, refusal) = lc::idle_window(&case(d));
        j.check("lifecycle", "idleWindow", vec![case(d)], object(vec![("ms", n(ms)), ("refusal", opt_s(refusal))]));
    }
    j.floor("idleWindow", 8);
    for (a, b) in [(1, 1), (1, 2), (7, 3)] {
        j.check("lifecycle", "idleVerdict", vec![n(a as f64), n(b as f64)], s(lc::idle_verdict(a, b)));
    }
    j.floor("idleVerdict", 2);
    for p in PLATFORMS {
        j.check("lifecycle", "ensureCommand", vec![s(p)], command(lc::ensure_command(p)));
        j.check("lifecycle", "supervisorQuery", vec![s(p)], command(lc::supervisor_query(p)));
    }
    let xmls = [
        "null",
        "\"<Task><Settings><Enabled>false</Enabled></Settings></Task>\"",
        "\"<Task><Settings><Enabled>true</Enabled></Settings></Task>\"",
        "\"<Task></Task>\"",
        "\"<Settings><Enabled>false</Enabled>\"",
        "\"<Enabled>false</Enabled><Settings></Settings>\"",
        "\"<Settings></Settings><Settings><Enabled>false</Enabled></Settings>\"",
    ];
    let mut verdicts = Vec::new();
    for p in PLATFORMS {
        for x in xmls {
            let xml = case(x);
            let text = xml.as_str().map(|t| t.to_utf8_lossy());
            let sv = lc::supervisor_verdict(p, text.as_deref());
            let wire = object(vec![("verdict", s(sv.verdict)), ("reason", s(&sv.reason))]);
            j.check("lifecycle", "supervisorVerdict", vec![s(p), xml], wire.clone());
            verdicts.push((sv, wire));
        }
    }
    j.floor("supervisorVerdict", 5);
    for status in [0, 1, -1] {
        for (sv, wire) in &verdicts {
            for refused in [true, false] {
                let mine = opt_s(lc::ensure_notice(status, sv, refused));
                j.check("lifecycle", "ensureNotice", vec![n(status as f64), wire.clone(), JsValue::Bool(refused)], mine);
            }
        }
    }
    j.floor("ensureNotice", 2);
}

#[test]
fn listen_diagnoses_equal_node() {
    let mut j = judge();
    let values = ["511", "4096", "0", "-1", "1.5", "\"4096\"", "null", "~", "1e308", "-0"];
    for d in values {
        for k in values {
            let (asked, cap, capped) = listen::backlog_fields(&case(d), &case(k));
            let num = |x: Option<f64>| x.map_or(JsValue::Null, n);
            let mine = object(vec![("backlog", num(asked)), ("backlogCap", num(cap)), ("backlogCapped", JsValue::Bool(capped))]);
            j.check("backlog-ceiling", "backlogFields", vec![case(d), case(k)], mine);
        }
    }
    j.floor("backlogFields", 12);
    let preface = "PRI * HTTP/2.0\r\n\r\nSM\r\n\r\n";
    let openings = [String::new(), "P".into(), "PRI * HTTP/2.0\r\n".into(), preface.into(), format!("{preface}\u{0}\u{0}\u{4}"), "GET / HTTP/1.1\r\n".into(), "PRX".into(), "pri".into()];
    for opening in &openings {
        let bytes: Vec<u8> = opening.chars().map(|c| c as u8).collect();
        j.check("http2-preface", "looksLikeHttp2", vec![s(opening)], JsValue::Bool(listen::looks_like_http2(&bytes)));
        j.check("http2-preface", "mismatchNotice", vec![s(opening), s("HTTP/1.1")], opt_s(listen::mismatch_notice(&bytes, "HTTP/1.1")));
    }
    j.floor("looksLikeHttp2", 2);
    j.floor("mismatchNotice", 2);
}

#[test]
fn pool_equals_node() {
    let mut j = judge();
    for d in ["~", "null", "\"auto\"", "0", "1", "8", "9", "-1", "1.5", "\"4\"", "\"AUTO\""] {
        for c in ["12", "1", "0", "3", "~", "2.5", "100"] {
            for l in ["4", "1", "0", "~", "2", "20"] {
                let (size, refusal) = pool::pool_size(&case(d), &case(c), &case(l));
                j.check("worker-pool", "poolSize", vec![case(d), case(c), case(l)], object(vec![("size", n(size as f64)), ("refusal", opt_s(refusal))]));
            }
        }
    }
    j.floor("poolSize", 10);
    let counts = ["0", "1", "2", "3", "4", "5", "1.5", "\"2\"", "~"];
    for l in counts {
        for w in counts {
            let mine = match pool::assign_sockets(&case(l), &case(w)) {
                Ok(a) => object(vec![("assignment", JsValue::Array(a.iter().map(|t| JsValue::Array(t.iter().map(|x| n(*x as f64)).collect())).collect())), ("refusal", JsValue::Null)]),
                Err(e) => object(vec![("assignment", JsValue::Null), ("refusal", s(&e))]),
            };
            j.check("worker-pool", "assignSockets", vec![case(l), case(w)], mine);
        }
    }
    j.floor("assignSockets", 20);
    for loads in ["[]", "[3,1,2]", "[1,1]", "[-1,2]", "[1.5,2]", "[\"0\",5]", "[5,null,0]", "[2,0,0]", "null", "\"x\"", "[-1]"] {
        let mine = pool::next_worker(&case(loads)).map_or(-1.0, |i| i as f64);
        j.check("worker-pool", "nextWorker", vec![case(loads)], n(mine));
    }
    j.floor("nextWorker", 4);
    for size in ["0", "1", "2", "1.5", "\"1\"", "~"] {
        for id in ["\"a\"", "\"\"", "5", "~"] {
            for done in ["true", "false", "~", "\"true\""] {
                j.check("worker-pool", "mayOffload", vec![case(size), case(id), case(done)], JsValue::Bool(pool::may_offload(&case(size), &case(id), &case(done))));
            }
        }
    }
    j.floor("mayOffload", 2);
    j.check("worker-pool", "resolveAuto", vec![n(64.0), n(16.0)], n(pool::resolve_auto(&n(64.0), &n(16.0)) as f64));
}

fn observation(file: &str, recorded: Option<&str>, current: Option<&str>, error: Option<&str>) -> (stale::Observation, JsValue) {
    let o = |x: Option<&str>| x.map_or(JsValue::Null, s);
    let wire = object(vec![("file", s(file)), ("recorded", o(recorded)), ("current", o(current)), ("error", o(error))]);
    let own = |x: Option<&str>| x.map(String::from);
    (stale::Observation { file: file.into(), recorded: own(recorded), current: own(current), error: own(error) }, wire)
}

#[test]
fn stale_code_equals_node() {
    let mut j = judge();
    let pool = [
        observation("b.js", Some("x"), Some("x"), None),
        observation("a.js", Some("x"), Some("y"), None),
        observation("B.js", Some("x"), None, None),
        observation("\u{e9}.js", Some("x"), Some("x"), Some("EACCES")),
        observation("Z.js", None, Some("y"), None),
    ];
    for mask in 0..(1usize << pool.len()) {
        let picked: Vec<&(stale::Observation, JsValue)> = pool.iter().enumerate().filter(|(i, _)| mask & (1 << i) != 0).map(|(_, p)| p).collect();
        let own: Vec<stale::Observation> = picked.iter().map(|p| p.0.clone()).collect();
        let r = stale::verdict(&own);
        let mine = object(vec![("stale", JsValue::Bool(r.stale)), ("checked", n(r.checked as f64)), ("reasons", strs(&r.reasons))]);
        j.check("stale-code", "verdict", vec![JsValue::Array(picked.iter().map(|p| p.1.clone()).collect())], mine);
    }
    j.floor("verdict", 24);
    let files = ["/a/b.js", "a\\b.js", "b.js", "/b.js", "\\b", "a/b/", "\u{e9}/x", "C:\\x\\y.js", "", "/x/node_modules/y.js", "a/b\\c.js"];
    for f in files {
        j.check("stale-code", "inScope", vec![s(f)], JsValue::Bool(stale::in_scope(f)));
        j.check("stale-code", "dirOf", vec![s(f)], stale::dir_of(f).map_or(JsValue::Null, s));
    }
    j.floor("dirOf", 6);
    for set in [vec![], files.to_vec(), vec!["/a/x.js", "/a/y.js", "/A/z.js", "/b/node_modules/q.js", "b.js"]] {
        let list: Vec<String> = set.iter().map(|t| t.to_string()).collect();
        j.check("stale-code", "watchedDirs", vec![strs(&list)], strs(&stale::watched_dirs(&list)));
    }
    j.floor("watchedDirs", 3);
}
