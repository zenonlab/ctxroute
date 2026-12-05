//! The sources' public functions equal Node's on shapes the exhaustive domains do not hold:
//! skill rules with cascaded defaults, malformed configs and payloads, the doc-id helpers, and
//! the full mcp candidate (label, level, server).

use ctxroute_jsvalue::{JsStr, JsValue};
use ctxroute_oracle::{Oracle, assert_same};
use ctxroute_sources::{mcp, skill, tool};
use ctxroute_oracle::testkit::case;

fn texts(v: Vec<JsStr>) -> JsValue {
    JsValue::Array(v.into_iter().map(JsValue::String).collect())
}

fn skill_fn(o: &mut Oracle, name: &str, args: &[JsValue]) -> JsValue {
    let mut full = vec![JsValue::from(name)];
    full.extend_from_slice(args);
    o.call("skill.fn", &full).unwrap_or_else(|e| panic!("node refused {name} {args:?}: {e}"))
}

const CONFIGS: &str = r#"[null, 0, "cfg", {}, {"skills": "ab"}, {"skills": ["x"]},
 {"skills": {"a": {"match": ["src", 3, "lib"], "scope": ["x"], "keys": ["-command"]}, "b": null, "c": {"rules": [{"pattern": "src", "exclude": ["t"]}, "r"]}},
  "defaults": {"skill": {"scope": ["d"], "exclude": ["e"], "keys": {"match": ["file_path"]}}}},
 {"skills": {"s": {"servers": ["srv", null, "srv/null"], "tool": "*", "exclude": ["zz"]}, "t": {"tool": ["Read", 0], "servers": "srv"}},
  "servers": {"srv": {"subToolParam": "args.op"}}},
 {"skills": {"s": {"servers": ["srv/7"]}}, "servers": {"srv": {"subToolParam": 0}}},
 {"skills": {"s": {"servers": ["srv/7"]}}, "servers": 0}]"#;

const PAYLOADS: &str = r#"[null, 0, "p", {}, {"toolName": "Read", "toolInput": {"file_path": "/w/src/a.js"}, "cwd": "/w"},
 {"toolName": "mcp__srv__run", "toolInput": {"args": {"op": 7}}}, {"toolName": "mcp__srv__run", "toolInput": "src"},
 {"toolName": "mcp__srv__", "toolInput": {"args": {"op": "x"}}}, {"toolName": 0, "toolInput": {"command": "ls src"}, "cwd": "/w/lib"},
 {"toolName": "Bash", "toolInput": {"command": "cd /w/src && make", "cwd": "/z"}}]"#;

#[test]
fn skill_functions_equal_node() {
    let mut o = Oracle::spawn().expect("oracle");
    let (configs, payloads) = (case(CONFIGS), case(PAYLOADS));
    for c in configs.as_array().expect("list") {
        assert_same!(JsValue::Array(skill::skill_rules(c)), skill_fn(&mut o, "skillRules", std::slice::from_ref(c)), "skillRules {c:?}");
        for p in payloads.as_array().expect("list") {
            let args = [c.clone(), p.clone()];
            assert_same!(texts(skill::matching_skills(c, p)), skill_fn(&mut o, "matchingSkills", &args), "matchingSkills {c:?} {p:?}");
            assert_same!(texts(skill::server_matches(c, p)), skill_fn(&mut o, "serverMatches", &args), "serverMatches {c:?} {p:?}");
            assert_same!(texts(skill::tool_matches(c, p)), skill_fn(&mut o, "toolMatches", &args), "toolMatches {c:?} {p:?}");
        }
    }
    for d in [JsValue::from("skill/ctxroute"), JsValue::from("x"), JsValue::Number(12345678.0)] {
        assert_same!(JsValue::String(skill::skill_name_from_doc(&d)), skill_fn(&mut o, "skillNameFromDoc", std::slice::from_ref(&d)));
    }
    let name = JsStr::from("ctxroute");
    assert_same!(JsValue::String(skill::pointer_body(&name)), skill_fn(&mut o, "pointerBody", &[JsValue::String(name.clone())]));
}

#[test]
fn tool_and_mcp_sources_equal_node_on_malformed_shapes() {
    let mut o = Oracle::spawn().expect("oracle");
    let docs = case(r#"[{"doc": "a.md", "fm": {"tool": "Read"}}, {"doc": "b.md", "fm": {"tool": ["*"], "scope": ["src"]}}, {"doc": "c.md", "fm": null},
        {"doc": 4, "fm": {"tool": [0]}}, {"doc": "e.md", "fm": {"tool": ["Read"], "exclude": ["read"]}}, {"fm": {"tool": ["*"]}}]"#);
    let docs = docs.as_array().expect("list");
    for p in case(PAYLOADS).as_array().expect("list") {
        let node = o.call("tool.matchingDocs", &[JsValue::Array(docs.to_vec()), p.clone()]).expect("call");
        assert_same!(JsValue::Array(tool::matching_docs(docs, p)), node, "tool {p:?}");
    }
    let configs = case(r#"[{}, {"servers": {"srv": {"subToolParam": "args.op"}}}, {"servers": {"srv": {"subToolParam": "args"}}}]"#);
    let payloads = case(r#"[{}, {"toolName": "mcp__srv__run", "toolInput": {"args": {"op": "list"}}}, {"toolName": "mcp__srv__run", "toolInput": {"args": {"op": ".."}}},
        {"toolName": "mcp__srv__run", "toolInput": 0}, {"toolName": "mcp__a-b_c__d"}, {"toolName": "Read"}]"#);
    for c in configs.as_array().expect("list") {
        for p in payloads.as_array().expect("list") {
            let rust: Vec<JsValue> = mcp::matching_docs(c, p)
                .into_iter()
                .map(|d| {
                    let mut out = ctxroute_jsvalue::JsObject::new();
                    out.insert("doc".into(), JsValue::String(d.doc));
                    out.insert("sourceLabel".into(), JsValue::String(d.source_label));
                    out.insert("level".into(), JsValue::from(d.level));
                    out.insert("server".into(), d.server.map_or(JsValue::Null, JsValue::String));
                    JsValue::Object(out)
                })
                .collect();
            assert_same!(JsValue::Array(rust), o.call("mcp.matchingDocs", &[c.clone(), p.clone()]).expect("call"), "mcp {c:?} {p:?}");
        }
    }
}
