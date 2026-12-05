//! `daemon-ensure` against Node's `ensure` and `kernelRefuses`, with a SCRIPTED runner on both
//! sides (the real scheduled task is never touched): every command the hook runs, in order, and
//! `{ asked, notice }`, over a started request, a failed or killed or throwing one, every
//! scheduler answer (disabled, enabled, no settings, empty, failed, throwing), every probe answer,
//! and the platforms with no supervisor. The probe itself runs against a real listener and a
//! closed port.

use ctxroute_hooks::daemon_ensure::{Answer, ensure, kernel_refuses};
use ctxroute_jsops::prop;
use ctxroute_jsvalue::{JsValue, object, parse};
use ctxroute_oracle::{Oracle, same};

const DISABLED: &str = "<Task><Settings><Enabled>false</Enabled></Settings></Task>";
const ENABLED: &str = "<Task><Settings><Enabled>true</Enabled></Settings></Task>";

fn answer(step: &JsValue) -> Result<Answer, ()> {
    if step.as_str().is_some() || matches!(step, JsValue::Undefined) {
        return Err(());
    }
    let status = prop(step, &"status".into()).as_f64().map(|n| n as i64);
    let stdout = prop(step, &"stdout".into()).as_str().map(|s| s.to_utf8_lossy());
    Ok(Answer { status, stdout })
}

fn rust_side(platform: &str, script: &JsValue) -> JsValue {
    let mut steps = prop(script, &"runs".into()).as_array().map(<[JsValue]>::to_vec).unwrap_or_default().into_iter();
    let refused = prop(script, &"refused".into());
    let mut calls = Vec::new();
    let done = {
        let calls_run = &mut calls;
        let mut run = |file: &str, args: &[String], capture: bool| {
            calls_run.push(object(vec![("file", file.into()), ("args", JsValue::Array(args.iter().map(|a| JsValue::from(a.as_str())).collect())), ("capture", JsValue::Bool(capture))]));
            let step = steps.next().unwrap_or(JsValue::Undefined);
            answer(&step)
        };
        let mut probed = false;
        let mut probe = || {
            probed = true;
            match &refused {
                JsValue::Bool(b) => Ok(Some(*b)),
                JsValue::Null => Ok(None),
                _ => Err(()),
            }
        };
        let d = ensure(platform, &mut run, &mut probe);
        (d, probed)
    };
    if done.1 {
        calls.push("probe".into());
    }
    let asked = done.0.asked.map_or(JsValue::Null, |(f, a)| object(vec![("file", f.into()), ("args", JsValue::Array(a.iter().map(|x| JsValue::from(x.as_str())).collect()))]));
    let notice = done.0.notice.map_or(JsValue::Null, |n| JsValue::from(n.as_str()));
    object(vec![("result", object(vec![("asked", asked), ("notice", notice)])), ("calls", JsValue::Array(calls))])
}

#[test]
fn ensure_equals_node() {
    let mut oracle = Oracle::spawn().expect("oracle");
    let run = |s: &str| format!(r#"{{"status":{s}}}"#);
    let query = |s: &str, out: &str| format!(r#"{{"status":{s},"stdout":{out:?}}}"#);
    let mut scripts: Vec<(&str, String)> = vec![("win32", format!(r#"{{"runs":[{}],"refused":true}}"#, run("0")))];
    let failures = [run("1"), run("null"), "\"throw\"".to_string()];
    let queries = [query("0", DISABLED), query("0", ENABLED), query("0", "<Task></Task>"), query("0", ""), query("1", DISABLED), "\"throw\"".to_string()];
    for f in &failures {
        for q in &queries {
            for r in ["true", "false", "null", "\"throw\""] {
                scripts.push(("win32", format!(r#"{{"runs":[{f},{q}],"refused":{r}}}"#)));
            }
        }
    }
    for p in ["linux", "darwin"] {
        scripts.push((p, format!(r#"{{"runs":[{}],"refused":true}}"#, run("1"))));
    }
    let mut notices = 0;
    for (platform, text) in &scripts {
        let script = parse(&text.as_str().into()).expect("script");
        let expected = oracle.call("ensure.run", &[JsValue::from(*platform), script.clone()]).expect("node");
        let got = rust_side(platform, &script);
        assert!(same(&got, &expected), "{platform} {text}\n rust {got:?}\n node {expected:?}");
        notices += usize::from(!matches!(prop(&prop(&got, &"result".into()), &"notice".into()), JsValue::Null));
    }
    assert!(scripts.len() > 70 && notices == failures.len(), "{} scripts, {notices} notices: the domain did not reach the notice", scripts.len());
}

#[test]
fn kernel_probe_equals_node() {
    let mut oracle = Oracle::spawn().expect("oracle");
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let open = listener.local_addr().unwrap().port();
    let closed = {
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        l.local_addr().unwrap().port()
    };
    for (port, want) in [(open, Some(false)), (closed, Some(true))] {
        let node = oracle.call("ensure.probe", &[JsValue::from("127.0.0.1"), JsValue::Number(f64::from(port))]).expect("node");
        let rust = kernel_refuses("127.0.0.1", port);
        assert_eq!(rust, want, "port {port}");
        assert!(same(&rust.map_or(JsValue::Null, JsValue::Bool), &node), "port {port}: node {node:?}");
    }
}
