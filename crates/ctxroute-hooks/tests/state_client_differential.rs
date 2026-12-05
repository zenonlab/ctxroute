//! The client of the state owner against `src/hooks/state-client.js`, both speaking to the SAME
//! scripted Node HTTP server on a kernel address: a JSON answer, an answer in chunks, an empty
//! body, a body that is not JSON, a 500 status (not read), an answer cut before its declared end,
//! a peer that hangs up, the gate route with its frame coordinates, and no server at all (the
//! kernel's own error code). The server also says what each client SENT: method, route,
//! content type and length, body.

use std::collections::BTreeMap;

use ctxroute_hooks::state_client::{ask, request};
use ctxroute_journal::io_code;
use ctxroute_jsops::prop;
use ctxroute_jsvalue::{JsStr, JsValue, object, parse};
use ctxroute_oracle::Oracle;
use ctxroute_paths::runtime::{Host, node_platform};
use ctxroute_profile::ROUTES;

fn read(p: &JsStr) -> Option<String> {
    std::fs::read(p.to_utf8_lossy()).ok().map(|b| String::from_utf8_lossy(&b).into_owned())
}

fn is_dir(p: &JsStr) -> Option<bool> {
    std::fs::metadata(p.to_utf8_lossy()).ok().map(|m| m.is_dir())
}

fn address(tag: &str) -> String {
    if cfg!(windows) {
        format!(r"\\.\pipe\ctxroute-http-test-{tag}-{}", std::process::id())
    } else {
        std::env::temp_dir().join(format!("ctxroute-http-test-{tag}-{}.sock", std::process::id())).to_string_lossy().into_owned()
    }
}

fn reply_value(r: ctxroute_hooks::state_client::Reply) -> JsValue {
    let code = r.error.as_ref().and_then(io_code).map_or(JsValue::Null, |c| JsValue::from(c.as_str()));
    object(vec![("response", r.response.unwrap_or(JsValue::Null)), ("code", code)])
}

#[test]
fn state_client_equals_node() {
    let mut oracle = Oracle::spawn().expect("oracle");
    let mut call = |name: &str, args: Vec<JsValue>| oracle.call(name, &args).unwrap_or_else(|e| panic!("{name}: {e}"));
    let base = std::env::temp_dir().join(format!("ctxroute-http-state-{}", std::process::id()));
    let env: BTreeMap<&str, String> = BTreeMap::from([
        ("CTXROUTE_STATE_DIR", base.to_string_lossy().into_owned()),
        ("CTXROUTE_CONFIG_PATH", base.join("absent.json").to_string_lossy().into_owned()),
    ]);
    let env_fn = |n: &str| env.get(n).cloned();
    let root = JsStr::from(base.to_string_lossy().as_ref());
    let h = Host { env: &env_fn, argv: vec![JsValue::from("node")], home: root.clone(), root: root.clone(), cwd: root, platform: node_platform().into(), read: &read, is_dir: &is_dir };
    let env_value = object(env.iter().map(|(k, v)| (*k, JsValue::from(v.as_str()))).collect());
    let live = address("live");
    call("http.serve", vec![JsValue::from(live.as_str())]);
    let behaviours = parse(&JsStr::from(
        r#"[{"body":"{\"answer\":[1,\"two\"]}"}, {"chunks":["{\"a\"",":2}"]}, {"body":""}, {"body":"not json"},
            {"status":500,"body":"{\"x\":1}"}, {"cut":"{\"partial\""}, {"hangup":true}]"#,
    ))
    .unwrap();
    let payload = object(vec![("tool_name", JsValue::from("Edit")), ("text", JsValue::from("caf\u{e9} \u{1f4c4}"))]);
    let mut answered = 0;
    for (i, b) in behaviours.as_array().unwrap().iter().enumerate() {
        let route = format!("{}?case={i}", ROUTES.turn);
        call("http.next", vec![b.clone()]);
        let mine = reply_value(request(&h, &route, &payload, Some(&live)).unwrap());
        call("http.next", vec![b.clone()]);
        let node = call("client.request", vec![env_value.clone(), JsValue::from(route.as_str()), payload.clone(), JsValue::from(live.as_str())]);
        assert_eq!(mine, node, "behaviour {b:?}");
        answered += usize::from(prop(&mine, &"response".into()) != JsValue::Null);
        let seen = call("http.received", vec![]);
        let seen = seen.as_array().unwrap();
        assert_eq!(seen.len(), 2, "the server must have seen both clients for {b:?}");
        assert_eq!(seen[0], seen[1], "the two clients sent different requests for {b:?}");
    }
    assert!(answered >= 3, "only {answered} answer(s) parsed: the comparison saw mostly failures");
    call("http.next", vec![object(vec![("body", JsValue::from("{}"))])]);
    ask(&h, &payload, &JsValue::Number(3.0), &JsValue::Undefined, Some(&live)).unwrap();
    let seen = call("http.received", vec![]);
    assert_eq!(prop(&seen.as_array().unwrap()[0], &"url".into()), JsValue::from(format!("{}?frame=3&frames=1", ROUTES.gate).as_str()));
    call("http.close", vec![]);
    let gone = address("absent");
    let mine = reply_value(request(&h, ROUTES.turn, &payload, Some(&gone)).unwrap());
    let node = call("client.request", vec![env_value, JsValue::from(ROUTES.turn), payload, JsValue::from(gone.as_str())]);
    assert_eq!(mine, node, "no server");
    assert_ne!(prop(&mine, &"code".into()), JsValue::Null, "no server must carry the kernel's code");
}
