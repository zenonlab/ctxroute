//! P3 proof for the `tool`, `mcp` and `skill` sources: on the Node repository's exhaustive
//! domains, the Rust verdict equals the Node engine's AND the independent model's
//! (`language-spec.js`), case by case (mcp: the candidate LIST, order included).

use ctxroute_jsvalue::{JsStr, JsValue};
use ctxroute_oracle::{Oracle, same};
use ctxroute_specdomain::sources::{MCP_NAMES, SKILL_TOOL_NAMES, TOOL_NAMES, bodies, mcp_configs, mcp_inputs, skill_config, skill_cwds, skill_entries, skill_inputs, tool_fms};
use ctxroute_specdomain::{SPEC_TEST, SPEC_TEST_SHA256};
use ctxroute_sources::{mcp, skill, tool};
use ctxroute_jsvalue::{object};

fn oracle() -> Oracle {
    let mut o = Oracle::spawn().expect("oracle");
    let hash = o.call("repo.sha256", &[JsValue::from(SPEC_TEST)]).expect("call");
    assert_eq!(hash, JsValue::from(SPEC_TEST_SHA256), "{SPEC_TEST} changed: re-port its generators into ctxroute-specdomain");
    o
}

fn names(list: &[&str]) -> Vec<JsValue> {
    list.iter().map(|n| JsValue::from(*n)).collect()
}

fn verdicts(node: &JsValue, key: &str) -> Vec<u8> {
    node.get(key).and_then(JsValue::as_str).map(JsStr::to_utf8_lossy).expect("verdicts").into_bytes()
}

/// Rust == Node engine == spec on every case; both verdicts must occur (anti-vacuity).
fn compare(label: &str, rust: &[u8], node: &JsValue, floor: usize) {
    let (engine, spec) = (verdicts(node, "engine"), verdicts(node, "spec"));
    assert!(rust.len() >= floor && rust.len() == engine.len(), "{label}: {} cases, floor {floor}", rust.len());
    let bad: Vec<usize> = (0..rust.len()).filter(|&i| rust[i] != engine[i] || rust[i] != spec[i]).collect();
    let on = rust.iter().filter(|&&b| b == b'1').count();
    assert!(on > 0 && on < rust.len(), "{label}: one verdict only ({on} of {})", rust.len());
    assert!(bad.is_empty(), "{label}: {} divergence(s), first cases {:?}", bad.len(), &bad[..bad.len().min(5)]);
}

fn bit(b: bool) -> u8 {
    if b { b'1' } else { b'0' }
}

#[test]
fn tool_source_equals_node_engine_and_spec() {
    let mut o = oracle();
    let (fms, tools, inputs) = (tool_fms(), names(&TOOL_NAMES), bodies());
    let node = o.call("spec.toolMatrix", &[JsValue::Array(fms.clone()), JsValue::Array(tools.clone()), JsValue::Array(inputs.clone())]).expect("call");
    let mut rust = Vec::new();
    for fm in &fms {
        let docs = [object(vec![("doc", JsValue::from("d.md")), ("fm", fm.clone())])];
        for t in &tools {
            rust.extend(inputs.iter().map(|i| bit(!tool::matching_docs(&docs, &object(vec![("toolName", t.clone()), ("toolInput", i.clone())])).is_empty())));
        }
    }
    compare("tool", &rust, &node, 10_000);
}

#[test]
fn mcp_source_equals_node_engine_and_spec_order_included() {
    let mut o = oracle();
    let (configs, tools, inputs) = (mcp_configs(), names(&MCP_NAMES), mcp_inputs());
    let node = o.call("spec.mcpMatrix", &[JsValue::Array(configs.clone()), JsValue::Array(tools.clone()), JsValue::Array(inputs.clone())]).expect("call");
    let (engine, spec) = (node.get("engine").and_then(JsValue::as_array).expect("engine"), node.get("spec").and_then(JsValue::as_array).expect("spec"));
    let mut i = 0;
    let mut non_empty = 0;
    for c in &configs {
        for t in &tools {
            for input in &inputs {
                let docs = mcp::matching_docs(c, &object(vec![("toolName", t.clone()), ("toolInput", input.clone())]));
                let rust = JsValue::Array(docs.into_iter().map(|d| JsValue::String(d.doc)).collect());
                non_empty += usize::from(rust.as_array().is_some_and(|l| !l.is_empty()));
                assert!(same(&rust, &engine[i]) && same(&rust, &spec[i]), "mcp case {i}: rust {rust:?} node {:?} spec {:?}", engine[i], spec[i]);
                i += 1;
            }
        }
    }
    assert!(i >= 10_000 && non_empty > 100 && non_empty < i, "mcp: {i} cases, {non_empty} with candidates");
}

#[test]
fn skill_source_equals_node_engine_and_spec_on_three_dimensions() {
    let mut o = oracle();
    let (config, entries, tools, inputs, cwds) = (skill_config(), skill_entries(), names(&SKILL_TOOL_NAMES), skill_inputs(), skill_cwds());
    let args = [config.clone(), JsValue::Array(entries.clone()), JsValue::Array(tools.clone()), JsValue::Array(inputs.clone()), JsValue::Array(cwds.to_vec())];
    let node = o.call("spec.skillMatrix", &args).expect("call");
    let mut rust = Vec::new();
    for entry in &entries {
        let mut cfg = config.as_object().expect("config").clone();
        cfg.insert("skills".into(), object(vec![("s", entry.clone())]));
        let cfg = JsValue::Object(cfg);
        for t in &tools {
            for input in &inputs {
                for cwd in &cwds {
                    let payload = object(vec![("toolName", t.clone()), ("toolInput", input.clone()), ("cwd", cwd.clone())]);
                    rust.push(bit(!skill::matching_skills(&cfg, &payload).is_empty()));
                }
            }
        }
    }
    compare("skill", &rust, &node, 100_000);
}
