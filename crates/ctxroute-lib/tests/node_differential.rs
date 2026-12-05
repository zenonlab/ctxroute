//! `ctxroute-lib` equals `src/lib-pure.js` through the oracle, function by function, on a shared
//! domain of JSON values (every type, hostile names, flags, configs) and on every pair of it.

use ctxroute_jsvalue::{JsStr, JsValue};
use ctxroute_lib as lib;
use ctxroute_oracle::{Oracle, assert_same};
use ctxroute_jsvalue::{object};
use ctxroute_oracle::testkit::case;

fn s(v: JsStr) -> JsValue {
    JsValue::String(v)
}

fn opt_s(v: Option<JsStr>) -> JsValue {
    v.map_or(JsValue::Null, s)
}

const TEXTS: &str = r#"[null, true, false, 0, -1, 5, 2.5, "", "abc", "sess-1_ok", "a/b", "..", ".", "x\u0000y", "a\\b", "\u00e9 \u00fc",
 "mcp__stripe__pay", "mcp__qa-tools__run_check", "mcp__plugin_discord_discord__send", "mcp__../../etc__x", "mcp___x__y",
 "mcp__a__", "mcp__a_b__c_d__e", "mcp__a_", "mcp__a-__b", "Bash", "*", "stripe", "3", "0", "-0", "1.5", " 2 ", "0x10",
 "whitelist", "blacklist", "none", "dumb", "smart", "once", "ECONNREFUSED", "ENOENT", "EACCES", [], ["stripe"], ["*"],
 ["Bash", "x"], [1, 2], ["a", null, ["b"]], [5], {}, {"refused": true}, {"refused": 1}, {"a": {"b": "c"}}, {"a": [1, "x"]}]"#;

fn domain() -> Vec<JsValue> {
    let mut v = case(TEXTS).as_array().expect("list").to_vec();
    v.push(JsValue::Undefined);
    v.push(JsValue::Number(f64::NAN));
    v
}

fn call(o: &mut Oracle, name: &str, args: &[JsValue]) -> JsValue {
    let mut full = vec![JsValue::from(name)];
    full.extend_from_slice(args);
    o.call("lib", &full).expect("call")
}

#[test]
fn single_argument_functions_equal_node() {
    let mut o = Oracle::spawn().expect("oracle");
    let d = domain();
    assert!(d.len() > 50, "anti-vacuity");
    for v in &d {
        let a = std::slice::from_ref(v);
        assert_same!(s(lib::sanitize_session_id(v)), call(&mut o, "sanitizeSessionId", a), "sanitize {v:?}");
        assert_same!(opt_s(lib::server_name(v)), call(&mut o, "serverName", a), "serverName {v:?}");
        assert_same!(JsValue::Bool(lib::is_safe_path_segment(v)), call(&mut o, "isSafePathSegment", a), "safe {v:?}");
        let (frame, frames) = lib::parse_frame_args(v);
        assert_same!(object(vec![("frame", JsValue::Number(frame)), ("nbFrames", JsValue::Number(frames))]), call(&mut o, "parseFrameArgs", a), "frames {v:?}");
        let notice = lib::refusal_notice(v, &JsValue::Undefined);
        let expected = object(vec![("say", JsValue::Bool(notice.is_some())), ("message", JsValue::from(notice.unwrap_or("")))]);
        assert_same!(expected, call(&mut o, "refusalNotice", &[v.clone(), JsValue::Undefined]), "refusal {v:?}");
    }
    let constants = o.call("lib.constants", &[]).expect("call");
    assert_eq!(constants.get("notice"), Some(&JsValue::from(lib::REFUSAL_NOTICE)));
    assert_eq!(constants.get("codes"), Some(&JsValue::Array(lib::REFUSAL_CODES.iter().map(|c| JsValue::from(*c)).collect())));
}

#[test]
fn pair_functions_equal_node() {
    let mut o = Oracle::spawn().expect("oracle");
    let d = domain();
    let mut pairs = 0;
    for a in &d {
        for b in &d {
            let args = [a.clone(), b.clone()];
            assert_same!(s(lib::scope_id(a, b)), call(&mut o, "scopeId", &args), "scopeId {a:?} {b:?}");
            let server = b.as_str().cloned();
            let node_suffix = call(&mut o, "toolSuffix", &args);
            if b.as_str().is_some() || !ctxroute_jsops::truthy(b) {
                assert_same!(opt_s(lib::tool_suffix(a, server.as_ref())), node_suffix, "toolSuffix {a:?} {b:?}");
            }
            assert_same!(opt_s(lib::get_by_path(a, b)), call(&mut o, "getByPath", &args), "getByPath {a:?} {b:?}");
            assert_same!(s(lib::format_system_message(a, b)), call(&mut o, "formatSystemMessage", &args), "badge {a:?} {b:?}");
            assert_same!(s(lib::join_system_message(a, b)), call(&mut o, "joinSystemMessage", &args), "join {a:?} {b:?}");
            assert_same!(lib::moment_invocation(a, b), call(&mut o, "momentInvocation", &args), "moment {a:?} {b:?}");
            assert_same!(JsValue::Bool(lib::resolved_target(a, b)), call(&mut o, "resolvedTarget", &args), "target {a:?} {b:?}");
            let notice = lib::refusal_notice(a, b);
            assert_eq!(Some(&JsValue::Bool(notice.is_some())), call(&mut o, "refusalNotice", &args).get("say"), "refusal {a:?} {b:?}");
            pairs += 1;
        }
    }
    assert!(pairs > 2500, "anti-vacuity: {pairs}");
}

#[test]
fn config_and_wiring_functions_equal_node() {
    let mut o = Oracle::spawn().expect("oracle");
    let configs = case(
        r#"[{}, {"servers": 0}, {"servers": {"stripe": {"threshold": 2, "mode": "dumb", "subToolParam": "args.tool"}}, "defaultThreshold": 7, "mode": "once"},
        {"servers": {"stripe": {"threshold": 2.5, "mode": ""}}, "defaultThreshold": "3", "mode": 0}, {"servers": {"stripe": 1}, "enabled": false, "showNotification": 0},
        {"servers": {"stripe": {"subToolParam": "op"}}, "filterMode": "whitelist", "filterList": ["stripe"]}, {"filterMode": "blacklist", "filterList": ["stripe", "*"], "enabled": "false"},
        {"servers": {"stripe": {"subToolParam": "op"}, "3": {"threshold": 9}}, "filterMode": "none"}]"#,
    );
    let servers = case(r#"["stripe", "qa", "", "../x", 3, null, "a/b"]"#);
    let tools = case(r#"["mcp__stripe__pay", "mcp__stripe__", "mcp__stripe__a/b", "mcp__stripe__op1", "Bash", 7]"#);
    let inputs = case(r#"[{}, {"op": "op1"}, {"op": "pay"}, {"op": ".."}, {"args": {"tool": "refund"}}, {"op": 12}, null]"#);
    let mut cases = 0;
    for c in configs.as_array().expect("list") {
        assert_same!(JsValue::Bool(lib::is_framework_enabled(c)), call(&mut o, "isFrameworkEnabled", &[c.clone()]));
        assert_same!(JsValue::Bool(lib::should_show_notification(c)), call(&mut o, "shouldShowNotification", &[c.clone()]));
        for sv in servers.as_array().expect("list") {
            let a = [c.clone(), sv.clone()];
            assert_same!(JsValue::Number(lib::threshold_for(c, sv)), call(&mut o, "thresholdFor", &a), "threshold {c:?} {sv:?}");
            assert_same!(lib::mode_for(c, sv), call(&mut o, "modeFor", &a), "mode {c:?} {sv:?}");
            assert_same!(JsValue::Bool(lib::is_server_active(c, sv)), call(&mut o, "isServerActive", &a), "active {c:?} {sv:?}");
            for t in tools.as_array().expect("list") {
                let mode = c.field("filterMode").clone();
                let list = c.field("filterList").clone();
                assert_same!(JsValue::Bool(lib::target_excluded(&mode, &list, t)), call(&mut o, "targetExcluded", &[mode.clone(), list.clone(), t.clone()]));
                for i in inputs.as_array().expect("list") {
                    let rust = JsValue::Array(
                        lib::doc_candidate_paths(c, sv, t, i)
                            .into_iter()
                            .map(|k| object(vec![("relPath", s(k.rel_path)), ("sourceLabel", s(k.source_label)), ("level", JsValue::from(k.level))]))
                            .collect(),
                    );
                    assert_same!(rust, call(&mut o, "docCandidatePaths", &[c.clone(), sv.clone(), t.clone(), i.clone()]), "candidates {c:?} {sv:?} {t:?} {i:?}");
                    cases += 1;
                }
            }
        }
    }
    assert!(cases > 2000, "anti-vacuity: {cases}");
}

#[test]
fn cadence_and_argv_functions_equal_node() {
    let mut o = Oracle::spawn().expect("oracle");
    let d = domain();
    let modes = case(r#"["dumb", "smart", "once", "", null]"#);
    let numbers = case(r#"[0, 1, 4, "4", "10", [2], [10], null, "x"]"#);
    for m in modes.as_array().expect("list") {
        for seen in [JsValue::Bool(false), JsValue::Bool(true), JsValue::Number(0.0), JsValue::from("y")] {
            for since in numbers.as_array().expect("list") {
                for th in numbers.as_array().expect("list") {
                    let a = [m.clone(), seen.clone(), since.clone(), th.clone()];
                    assert_same!(JsValue::Bool(lib::should_inject_for(m, &seen, since, th)), call(&mut o, "shouldInjectFor", &a), "{a:?}");
                }
            }
        }
    }
    let profiles = case(r#"{"claudeCode": {"x": 1}, "codex": 0, "3": "three", "undefined": 9}"#);
    let profile_object = profiles.as_object().expect("object");
    for v in &d {
        for flag in ["--harness", "--budget", "--frames", "--frame"] {
            for argv in [vec![JsValue::from(flag), v.clone()], vec![v.clone(), JsValue::from(flag)], vec![JsValue::from("--frames"), JsValue::from("4"), JsValue::from(flag), v.clone()]] {
                let arr = JsValue::Array(argv.clone());
                let budget = lib::declared_budget(&argv).map_or(JsValue::Undefined, JsValue::Number);
                assert_same!(budget, call(&mut o, "declaredBudget", &[arr.clone()]), "budget {argv:?}");
                let id = lib::declared_harness_id(&argv, profile_object).unwrap_or(JsValue::Undefined);
                assert_same!(id, call(&mut o, "declaredHarnessId", &[arr.clone(), profiles.clone()]), "harness id {argv:?}");
                let entry = lib::declared_harness(&argv, profile_object).unwrap_or(JsValue::Undefined);
                assert_same!(entry, call(&mut o, "declaredHarness", &[arr.clone(), profiles.clone()]), "harness {argv:?}");
                let (frame, frames) = lib::parse_frame_args(&arr);
                assert_same!(object(vec![("frame", JsValue::Number(frame)), ("nbFrames", JsValue::Number(frames))]), call(&mut o, "parseFrameArgs", &[arr]), "frames {argv:?}");
            }
        }
        let dialect = object(vec![("eventField", JsValue::from("e")), ("event", JsValue::from("Post")), ("responseField", JsValue::from("r"))]);
        for data in [object(vec![("e", JsValue::from("Post")), ("r", v.clone())]), object(vec![("e", v.clone())]), v.clone()] {
            for dl in [dialect.clone(), v.clone()] {
                let rust = lib::after_answer(&data, &dl).unwrap_or(JsValue::Undefined);
                assert_same!(rust, call(&mut o, "afterAnswer", &[data.clone(), dl.clone()]), "afterAnswer {data:?} {dl:?}");
            }
        }
    }
}
