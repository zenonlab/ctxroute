//! The binary form of the command lane (decision D100): with a `program` in the machine facts,
//! every spawned declaration is `<program> <words><tail>` through the ONE table
//! (`programs::MODULE_WORDS`), equal to the Node form with only `node <root>/<module>` replaced;
//! an unknown module and an unusable program are named refusals; the splice owns BOTH forms so
//! one write migrates a Node-written wiring. Driven from the oracle's REAL manifest.

use ctxroute_jsvalue::{JsStr, JsValue, parse};
use ctxroute_oracle::testkit::case;
use ctxroute_wiring::{plan, programs, splice};

const PROGRAM: &str = "/opt/bin/ctxroute";
const ROOT: &str = "/r/ctxroute";

fn real_manifest() -> JsValue {
    let root = std::env::var("CTXROUTE_NODE_ORACLE").expect("CTXROUTE_NODE_ORACLE");
    let text = std::fs::read_to_string(std::path::Path::new(&root).join("wiring.json")).expect("manifest");
    parse(&JsStr::from(text.as_str())).expect("manifest JSON")
}

fn machine(program: Option<&str>) -> JsValue {
    let program = program.map_or(String::new(), |p| format!(",\"program\":{p}"));
    case(&format!("{{\"root\":\"{ROOT}\",\"frames\":3,\"afterFrames\":2,\"host\":\"127.0.0.1\",\"port\":4319,\"routePath\":\"/r\",\"laneFlag\":\"--client\",\"stateConsumers\":[\"doc-inject.js\",\"ctxroute-reset.js\",\"turn-count.js\"],\"settingsPath\":\"/s/settings.json\",\"optIns\":{{\"wrapUp\":true}}{program}}}"))
}

/// The manifest on the command transport, so the framed gate spawns too (every module spawns).
fn on_command(manifest: &JsValue) -> JsValue {
    let text = ctxroute_jsvalue::stringify(manifest, ctxroute_jsvalue::Indent::None).unwrap();
    case(&text.replacen("\"transport\":{\"kind\":\"http\"}", "\"transport\":{\"kind\":\"command\"}", 1))
}

fn commands(decls: &[JsValue]) -> Vec<String> {
    decls.iter().filter_map(|d| d.field("command").as_str().map(JsStr::to_utf8_lossy)).collect()
}

fn modules_of(manifest: &JsValue) -> Vec<String> {
    let mut m: Vec<String> = manifest.field("consumers").as_array().unwrap().iter().map(|c| c.field("module").as_str().unwrap().to_utf8_lossy()).collect();
    m.sort();
    m.dedup();
    m
}

#[test]
fn the_table_holds_exactly_the_modules_of_the_real_manifest() {
    let table: Vec<String> = programs::MODULE_WORDS.iter().map(|(m, _)| (*m).to_string()).collect();
    assert_eq!(table, modules_of(&real_manifest()), "one table entry per module the manifest wires, sorted, nothing extra");
}

#[test]
fn every_spawned_declaration_is_the_binary_and_equals_the_node_form_otherwise() {
    let manifest = on_command(&real_manifest());
    let node = plan::plan(&manifest, &machine(None)).expect("node form");
    let binary = plan::plan(&manifest, &machine(Some(&format!("\"{PROGRAM}\"")))).expect("binary form");
    let (node, binary) = (commands(&node), commands(&binary));
    assert!(binary.len() >= 14, "anti-vacuity: every consumer spawns on the command transport ({})", binary.len());
    assert_eq!(binary.len(), node.len());
    let rewritten: Vec<String> = node
        .iter()
        .map(|c| programs::MODULE_WORDS.iter().fold(c.clone(), |c, (m, w)| c.replace(&format!("node {ROOT}/{m}"), &format!("{PROGRAM} {w}"))))
        .collect();
    assert_eq!(binary, rewritten, "only `node <root>/<module>` changes");
    assert!(binary.iter().all(|c| c.starts_with(&format!("{PROGRAM} "))), "{binary:#?}");
    for expected in [
        format!("{PROGRAM} hook doc-inject --client --frame 1 --frames 3"),
        format!("{PROGRAM} doctor --quiet --settings /s/settings.json"),
        format!("{PROGRAM} corpus-tools lint-corpus --quiet"),
        format!("{PROGRAM} hook session-inject --harness claudeCode"),
    ] {
        assert!(binary.contains(&expected), "{expected} in {binary:#?}");
    }
}

#[test]
fn an_unknown_module_and_an_unusable_program_are_named_refusals() {
    let manifest = on_command(&real_manifest());
    let text = ctxroute_jsvalue::stringify(&manifest, ctxroute_jsvalue::Indent::None).unwrap();
    let unknown = case(&text.replacen("src/hooks/turn-count.js", "src/hooks/legacy-mcp-inject.js", 1));
    let refused = plan::plan(&unknown, &machine(Some(&format!("\"{PROGRAM}\"")))).unwrap_err();
    assert!(refused.contains("`src/hooks/legacy-mcp-inject.js` has no program in the shipped binary"), "{refused}");
    assert!(plan::plan(&unknown, &machine(None)).is_ok(), "the Node form keeps the Node vocabulary");
    for bad in ["\"/opt/my bin/ctxroute\"", "\"\"", "7"] {
        assert!(plan::plan(&manifest, &machine(Some(bad))).is_err(), "program {bad} is refused");
    }
}

fn entry(command: &str) -> String {
    format!("{{\"type\":\"command\",\"command\":\"{command}\",\"timeout\":5}}")
}

#[test]
fn the_splice_owns_both_forms_and_keeps_a_foreign_entry() {
    let settings = case(&format!(
        "{{\"hooks\":{{\"PreCompact\":[{{\"hooks\":[{},{},{}]}}]}}}}",
        entry(&format!("node {ROOT}/src/hooks/ctxroute-reset.js --client")),
        entry(&format!("{PROGRAM} hook ctxroute-reset --client")),
        entry("echo foreign"),
    ));
    let decls = case(&format!("[{{\"event\":\"PreCompact\",\"matcher\":null,\"type\":\"command\",\"command\":\"{PROGRAM} hook ctxroute-reset --client\",\"timeout\":5}}]"));
    let shape = case("{}");
    let both = splice::splice_owning(&settings, &decls, &JsValue::from(ROOT), Some(PROGRAM), &shape).expect("splice");
    assert_eq!(both.field("removed").as_f64(), Some(2.0), "the Node AND the binary entries are ours");
    let kept: Vec<String> = both.field("settings").field("hooks").field("PreCompact").as_array().unwrap()[0].field("hooks").as_array().unwrap().iter().map(|e| e.field("command").as_str().unwrap().to_utf8_lossy()).collect();
    assert_eq!(kept, vec![format!("{PROGRAM} hook ctxroute-reset --client"), "echo foreign".to_string()]);
    let node_only = splice::splice(&settings, &decls, &JsValue::from(ROOT), &shape).expect("splice");
    assert_eq!(node_only.field("removed").as_f64(), Some(1.0), "the Node port owns the Node form only");
}
