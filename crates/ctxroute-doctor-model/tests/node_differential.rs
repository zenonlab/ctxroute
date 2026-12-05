//! The doctor's decisions equal Node's `src/deploy-pure.js`, `src/doctor-wiring-pure.js` and
//! `src/harness-conformance.js`: generated wirings (spawn and http frames, gaps, duplicates,
//! split brains, other copies), payloads, addresses, launch arguments under both platforms'
//! path rules, and a scripted filesystem for the settings reader. Floors of distinct answers.

use ctxroute_doctor_model::{conformance, deploy, findings, notice, scan};
use ctxroute_jsvalue::{JsStr, JsValue};
use ctxroute_oracle::testkit::{Judge, case};
use ctxroute_paths::absolute;

fn s(t: &str) -> JsValue {
    JsValue::from(t)
}

fn arr(list: Vec<JsValue>) -> JsValue {
    JsValue::Array(list)
}

fn check(j: &mut Judge, module: &str, name: &str, args: Vec<JsValue>, mine: Result<JsValue, String>) {
    let mut call = vec![s(module), s(name)];
    call.extend(args);
    j.check("doctor.fn", name, call, mine);
}

#[test]
fn deploy_and_addresses_equal_node() {
    let mut j = Judge::spawn();
    for facts in [
        "{\"dirtyPaths\":[\"a\",null,3],\"suiteOk\":true}", "{\"dirtyPaths\":[],\"suiteOk\":0}", "{\"suiteOk\":true}", "{\"suiteOk\":true,\"verdict\":{\"state\":\"unmeasured\"}}",
        "{\"suiteOk\":true,\"verdict\":{\"state\":\"match\"}}", "{\"suiteOk\":true,\"verdict\":{\"state\":\"drift\",\"paths\":[\"src/x.js\"]}}", "{\"suiteOk\":1,\"verdict\":5}", "{\"dirtyPaths\":\"x\",\"suiteOk\":true,\"verdict\":{}}",
    ] {
        check(&mut j, "deploy", "planDeploy", vec![case(facts)], Ok(deploy::plan_deploy(&case(facts))));
    }
    j.floor("planDeploy", 6);
    for entries in ["[]", "null", "[{\"deployedHash\":\"a\",\"repoHash\":\"a\",\"relPath\":\"x\"}]", "[{\"deployedHash\":\"a\",\"repoHash\":\"b\",\"relPath\":\"x\"},{\"deployedHash\":1,\"repoHash\":1,\"relPath\":\"y\"},{\"relPath\":\"z\"},{\"deployedHash\":null,\"relPath\":\"w\"}]"] {
        check(&mut j, "wiring", "deployedDriftVerdict", vec![case(entries)], Ok(deploy::deployed_drift_verdict(&case(entries))));
    }
    j.floor("deployedDriftVerdict", 3);
    let argvs = [
        "[]", "5", "[\"--deployed\"]", "[\"--deployed\",\"\"]", "[\"--deployed\",\"-x\"]", "[\"--deployed\",\"rel/dir\"]", "[\"--deployed\",\"C:\\\\prod\"]", "[\"--deployed\",\"/prod\"]",
        "[\"--deployed\",\"\\\\\\\\srv\\\\share\"]", "[\"--deployed\",\"C:x\"]", "[\"--deployed\",\"/a\",\"--deployed\",\"/b\"]", "[\"x\",\"--deployed\",7]",
    ];
    for argv in argvs {
        for (platform, rule) in [("win32", &absolute::win32 as &dyn Fn(&JsStr) -> bool), ("posix", &absolute::posix)] {
            let mine = deploy::deployed_argument(&case(argv), rule).map(|o| o.map_or(JsValue::Undefined, JsValue::String));
            j.check("doctor.deployedArgument", "deployedArgument", vec![case(argv), s(platform)], mine);
        }
    }
    j.floor("deployedArgument", 8);
    let hosts = ["{\"host\":\"127.0.0.1\",\"localAddresses\":[\"127.0.0.1\"]}", "{\"host\":\"FE80::1%12\",\"localAddresses\":[\"fe80::1\"]}", "{\"host\":\"192.0.2.10\",\"localAddresses\":[\"127.0.0.1\",null,\"\"]}", "{\"host\":\"localhost\"}", "{\"host\":\"203.0.113.4\"}", "{}", "null", "0", "{\"host\":\"198.51.100.4444\",\"localAddresses\":[\"x\"]}"];
    for o in hosts {
        check(&mut j, "wiring", "declaredHostPresence", vec![case(o)], Ok(deploy::declared_host_presence(&case(o))));
        check(&mut j, "wiring", "normalizeAddress", vec![case(o).field("host").clone()], Ok(JsValue::String(deploy::normalize_address(case(o).field("host")))));
    }
    j.floor("declaredHostPresence", 6);
}

#[test]
fn conformance_equals_node() {
    let mut j = Judge::spawn();
    let payloads = [
        "{\"tool_name\":\"Bash\",\"tool_input\":{\"command\":\"ls /x\",\"target\":\"/a/b\",\"note\":\"a b/c\",\"list\":[\"/p/q\",{\"inner\":\"C:\\\\x\"}],\"n\":5},\"session_id\":\"s\",\"cwd\":\"/w\",\"transcript_path\":\"/t\",\"agent_id\":\"a\",\"agent_type\":\"t\"}",
        "{\"tool_name\":\"\",\"tool_input\":[]}", "{\"tool_name\":\"X\",\"tool_input\":{\"file_path\":\"/a\",\"dest\":\"/b\"}}", "null", "5", "{\"tool_name\":\"X\",\"tool_input\":\"str\",\"session_id\":\"\"}",
        "{\"tool_name\":\"X\",\"tool_input\":{\"\":\"/a/b\",\"z\":\"ab\",\"y\":\"a/\\u00e9\"},\"cwd\":\"/c\"}",
    ];
    for p in payloads {
        check(&mut j, "conformance", "conformance", vec![case(p)], Ok(conformance::conformance(&case(p))));
        let input = case(p).field("tool_input").clone();
        let custom = case("{\"pathKeys\":[\"target\"],\"commandKeys\":[],\"contentKeys\":[\"note\"]}");
        check(&mut j, "conformance", "candidateKeys", vec![input.clone(), custom.clone()], Ok(conformance::candidate_keys(&input, Some(&custom))));
        check(&mut j, "conformance", "contextCandidateKeys", vec![case(p)], Ok(conformance::context_candidate_keys(&case(p))));
    }
    let ctx = "{\"context_window\":{\"total_input_tokens\":5,\"Window\":{\"x\":1,\"TOKENS\":2.5}},\"tokens\":\"9\",\"list\":[{\"tokens\":1}],\"ctx\":{\"inf\":1e400}}";
    check(&mut j, "conformance", "contextCandidateKeys", vec![case(ctx)], Ok(conformance::context_candidate_keys(&case(ctx))));
    j.floor("conformance", 5);
    j.floor("candidateKeys", 3);
    j.floor("contextCandidateKeys", 2);
    for v in ["\"ab\"", "\"a/b\"", "\"a b/c\"", "\"C:\\\\x\"", "5", "\"abc\"", "\"a\\u2003/b\""] {
        check(&mut j, "conformance", "looksLikePath", vec![case(v)], Ok(JsValue::Bool(conformance::looks_like_path(&case(v)))));
    }
    j.floor("looksLikePath", 2);
    let profile = ctxroute_profile::harness_profile_value().field("WRAP_UP").clone();
    for wp in [profile, case("{\"x\":{\"sensor\":[1]},\"y\":{\"sensor\":\"absent\"},\"z\":{}}")] {
        check(&mut j, "conformance", "wrapUpSupport", vec![wp.clone()], Ok(conformance::wrap_up_support(&wp)));
    }
    j.floor("wrapUpSupport", 2);
    let ratios = ctxroute_profile::harness_profile_value().field("CHARS_PER_TOKEN").clone();
    let crafted = case("{\"x\":{\"sensor\":{}},\"y\":{\"sensor\":\"absent\"},\"z\":{},\"w\":{\"sensor\":[1]}}");
    let crafted_ratios = case("{\"x\":2,\"y\":3,\"z\":0,\"w\":\"2\"}");
    for (wp, r) in [(ctxroute_profile::harness_profile_value().field("WRAP_UP").clone(), ratios), (crafted, crafted_ratios)] {
        check(&mut j, "conformance", "shareSupport", vec![wp.clone(), r.clone()], Ok(conformance::share_support(&wp, &r)));
    }
    j.floor("shareSupport", 2);
}

fn http_frames(n: usize, total: usize, skip: Option<usize>) -> Vec<String> {
    (1..=n).filter(|k| Some(*k) != skip).map(|k| format!("{{\"type\":\"http\",\"url\":\"http://127.0.0.1:4319/gate?frame={k}&frames={total}\",\"timeout\":60}}")).collect()
}

fn spawn_frames(root: &str, n: usize, total: usize, lane: &str) -> Vec<String> {
    (1..=n).map(|k| format!("{{\"type\":\"command\",\"command\":\"node {root}/src/hooks/doc-inject.js {lane}--frame {k} --frames {total}\",\"timeout\":60}}")).collect()
}

fn settings(pre: &[String], post: &[String], peers: &str) -> String {
    format!(
        "{{\"x\":1,\"hooks\":{{\"PreCompact\":[{{\"hooks\":[{{\"type\":\"command\",\"command\":\"node /r/ctxroute/src/hooks/ctxroute-reset.js{peers}\"}}]}}],\"SessionStart\":[{{\"hooks\":[{{\"type\":\"command\",\"command\":\"node /r/ctxroute/src/hooks/session-inject.js\"}}]}}],\"UserPromptSubmit\":[{{\"hooks\":[{{\"type\":\"command\",\"command\":\"node /r/ctxroute/src/hooks/turn-count.js{peers}\"}},{{\"type\":\"command\",\"command\":\"node C:\\\\other\\\\ctxroute\\\\src\\\\hooks\\\\canari-check.js\"}}]}}],\"PreToolUse\":[{{\"hooks\":[{}]}}],\"PostToolUse\":[{{\"hooks\":[{}]}},{{\"matcher\":\"Write\",\"hooks\":[{{\"type\":\"command\",\"command\":\"node /r/ctxroute/src/hooks/doc-write-guard.js\"}}]}}]}}}}",
        pre.join(","),
        post.join(",")
    )
}

#[test]
fn wiring_findings_equal_node() {
    let mut j = Judge::spawn();
    let lane = " --lane=client";
    let wirings = vec![
        settings(&http_frames(3, 3, None), &http_frames(2, 2, None), lane),
        settings(&http_frames(3, 3, None), &http_frames(2, 2, None), ""),
        settings(&http_frames(4, 4, Some(2)), &[], lane),
        settings(&spawn_frames("/r/ctxroute", 3, 3, ""), &[], ""),
        settings(&spawn_frames("/elsewhere/ctxroute", 2, 3, "--lane=client "), &http_frames(1, 1, None), lane),
        settings(&[http_frames(2, 2, None), http_frames(2, 3, None)].concat(), &[], lane),
        String::from("{\"hooks\":{}}"),
        String::from("{\"hooks\":{\"PreToolUse\":[{\"hooks\":[{\"command\":\"node /r/legacy-mcp-inject.js\"},{\"url\":\"http://h/?frame=1&frames=1\"}]}]}}"),
        String::from("[{\"command\":\"node /r/ctxroute/doc-inject.js --frame 1 --frames 1\"}]"),
        String::from("{\"hooks\":{\"PreToolUse\":[{\"hooks\":[{\"url\":\"http://h/?frame=1&frames=99999999999\"}]}]}}"),
    ];
    let inputs = [
        "{\"wantedFrames\":3,\"wantedAfterFrames\":2,\"laneFlag\":\"--lane=client\",\"consumers\":[\"doc-inject.js\",\"ctxroute-reset.js\",\"turn-count.js\"],\"repoDir\":\"/r/ctxroute\"}",
        "{\"wantedFrames\":4,\"laneFlag\":\"\",\"consumers\":[\"turn-count.js\"],\"repoDir\":\"/r/ctxroute\"}",
        "{\"wantedFrames\":null,\"wantedAfterFrames\":null,\"laneFlag\":5,\"consumers\":[],\"repoDir\":null}",
    ];
    for w in &wirings {
        for i in inputs {
            let mut input = case(i);
            if let JsValue::Object(o) = &mut input {
                o.insert("settings".into(), case(w));
            }
            check(&mut j, "wiring", "wiringFindings", vec![input.clone()], findings::wiring_findings(&input));
        }
        check(&mut j, "wiring", "declarations", vec![case(w)], Ok(JsValue::texts(&scan::declarations(&case(w)))));
    }
    j.floor("wiringFindings", 20);
    j.floor("declarations", 8);
    for text in ["\"command\":\"node --frame 2 --frames 3\"", "x?frames=12&frame=4", "--frames  7x", "--frame\t1", "&frame=", "--framesx 2 --frame 9"] {
        for word in ["frame", "frames"] {
            check(&mut j, "wiring", "coord", vec![s(text), s(word)], Ok(JsValue::from(scan::coord(&JsStr::from(text), word))));
        }
        for base in ["doc-inject.js", "x.js"] {
            check(&mut j, "wiring", "filePath", vec![s(text), s(base)], Ok(scan::file_path(&JsStr::from(text), base).map_or(JsValue::Null, JsValue::String)));
        }
    }
    for text in ["\"command\":\"node C:/r/doc-inject.js\"", "a /b\"/c/doc-inject.js", "Z:\\a\\doc-inject.js and /e/doc-inject.js", "/doc-inject.js", "C:doc-inject.js"] {
        check(&mut j, "wiring", "filePath", vec![s(text), s("doc-inject.js")], Ok(scan::file_path(&JsStr::from(text), "doc-inject.js").map_or(JsValue::Null, JsValue::String)));
    }
    j.floor("coord", 4);
    j.floor("filePath", 4);
}

#[test]
fn notices_and_reader_equal_node() {
    let mut j = Judge::spawn();
    for input in [
        "{\"flagsGiven\":[],\"ranCount\":12,\"settingsPath\":\"/h/settings.json\",\"settingsExists\":true}", "{\"flagsGiven\":[\"--codex-hooks\"],\"ranCount\":3,\"settingsPath\":\"/h/s.json\",\"settingsExists\":false}",
        "{\"flagsGiven\":[\"--settings\",\"--codex-hooks\",\"--codex-config\",\"--deployed\"],\"ranCount\":40}", "{\"flagsGiven\":[\"--settings\"],\"ranCount\":1,\"settingsPath\":null}", "{\"ranCount\":0,\"settingsPath\":null}",
    ] {
        let mine = arr(notice::reduced_notice(&case(input)).iter().map(|l| s(l)).collect());
        check(&mut j, "wiring", "reducedNotice", vec![case(input)], Ok(mine));
    }
    j.floor("reducedNotice", 4);
    let raw = "[hooks.PreToolUse]\ncommand = \"node /r/codex-gate.js\"\n[[hooks.PostToolUse]]\nx = 1\n\"SessionStart\" : {\"command\":\"node /r/codex-gate.js\"}\nhooks.Stop node /r/other.js";
    for (file, wanted) in [("codex-gate.js", "2"), ("other.js", "1"), ("none.js", "3"), ("codex-gate.js", "null")] {
        let mine = notice::codex_after_finding(&JsStr::from(raw), &JsStr::from(file), &case(wanted));
        check(&mut j, "wiring", "codexAfterFinding", vec![s(raw), s(file), case(wanted)], Ok(mine));
        check(&mut j, "wiring", "hookEventsOf", vec![s(raw), s(file)], Ok(JsValue::texts(&scan::hook_events_of(&JsStr::from(raw), &JsStr::from(file)))));
    }
    j.floor("hookEventsOf", 3);
    let scripts = [
        ("[{\"ok\":\"{}\"}]", 3.0), ("[{\"code\":\"ENOENT\",\"message\":\"no\"},{\"code\":\"ENOENT\",\"message\":\"no\"},{\"ok\":\"late\"}]", 5.0), ("[{\"code\":\"ENOENT\",\"message\":\"no\"}]", 2.0),
        ("[{\"code\":\"EACCES\",\"message\":\"denied\"}]", 1.0), ("[{\"message\":\"odd\"}]", 1.0), ("[{\"code\":\"\",\"name\":\"\",\"message\":\"bare\"}]", 1.0),
    ];
    for (script, give_up_at) in scripts {
        let outcomes = case(script);
        let list = outcomes.items().to_vec();
        let mut reads = 0usize;
        let mine = {
            let signals_ref = std::cell::Cell::new(0f64);
            let out = notice::read_settings_through(
                &mut |_| {
                    let o = &list[reads.min(list.len() - 1)];
                    reads += 1;
                    match o.get("ok") {
                        Some(v) => Ok(v.as_str().map(|t| t.to_utf8_lossy()).unwrap_or_default()),
                        None => Err(notice::ReadFailure {
                            code: o.get("code").and_then(JsValue::as_str).map(|t| t.to_utf8_lossy()),
                            name: Some(o.get("name").and_then(JsValue::as_str).map_or("Error".into(), |t| t.to_utf8_lossy())),
                            message: o.field("message").as_str().map(|t| t.to_utf8_lossy()).unwrap_or_default(),
                        }),
                    }
                },
                "/h/settings.json",
                &mut || signals_ref.set(signals_ref.get() + 1.0),
                &mut || signals_ref.get() >= give_up_at,
            );
            out
        };
        j.check("doctor.readThrough", "readThrough", vec![s("/h/settings.json"), outcomes.clone(), JsValue::Number(give_up_at)], Ok(mine));
    }
    j.floor("readThrough", 5);
}
