//! The wiring generator equals Node's `src/wiring-plan.js` and `src/wiring-dialect.js`, driven
//! from the REAL manifests (`wiring.json` and the fictional TOML harness fixture) and from one
//! mutation per refusal: plan, splice, coordinates, bound, transport, dialect, render, serialize
//! and the splice obstacle. A refusal is compared by its exact message. Each function has a
//! floor of DISTINCT answers, so a grid that collapses to one case goes red.

use ctxroute_jsvalue::{JsObject, JsStr, JsValue, parse};
use ctxroute_oracle::testkit::{Judge, case};
use ctxroute_wiring::{coords, dialect, manifest, plan, render, splice};

fn s(t: &str) -> JsValue {
    JsValue::from(t)
}

fn node_file(rel: &str) -> JsValue {
    let root = std::env::var("CTXROUTE_NODE_ORACLE").expect("CTXROUTE_NODE_ORACLE");
    let text = std::fs::read_to_string(std::path::Path::new(&root).join(rel)).expect("manifest");
    parse(&JsStr::from(text.as_str())).expect("manifest JSON")
}

/// A copy of `v` with `path` set to `val` (`None` removes the key).
fn set(v: &JsValue, path: &[&str], val: Option<JsValue>) -> JsValue {
    let Some((first, rest)) = path.split_first() else { return val.unwrap_or(JsValue::Undefined) };
    match v {
        JsValue::Array(list) => {
            let i: usize = first.parse().expect("index");
            let mut list = list.clone();
            list[i] = set(&list[i], rest, val);
            JsValue::Array(list)
        }
        JsValue::Object(o) => {
            let mut out = JsObject::new();
            let mut seen = false;
            for (k, x) in o.iter() {
                if *k == JsStr::from(*first) {
                    seen = true;
                    if rest.is_empty() && val.is_none() {
                        continue;
                    }
                    out.insert(k.clone(), set(x, rest, val.clone()));
                } else {
                    out.insert(k.clone(), x.clone());
                }
            }
            if !seen && val.is_some() {
                out.insert((*first).into(), set(&JsValue::Undefined, rest, val));
            }
            JsValue::Object(out)
        }
        _ if val.is_some() => set(&JsValue::Object(JsObject::new()), path, val),
        _ => v.clone(),
    }
}

fn wire<T>(r: Result<T, String>, f: impl Fn(T) -> JsValue) -> Result<JsValue, String> {
    r.map(f)
}

/// This suite's call shape over the shared differential harness.
struct Calls(Judge);

impl Calls {
    fn check(&mut self, module: &str, name: &str, args: Vec<JsValue>, mine: Result<JsValue, String>) {
        let mut call = vec![s(module), s(name)];
        call.extend(args);
        self.0.check("wiring.fn", name, call, mine);
    }

    fn floor(&self, name: &str, min: usize) {
        self.0.floor(name, min);
    }
}

fn judge() -> Calls {
    Calls(Judge::spawn())
}
fn machine() -> JsValue {
    case("{\"root\":\"/r/ctxroute\",\"frames\":3,\"afterFrames\":2,\"host\":\"127.0.0.1\",\"port\":4319,\"routePath\":\"/route-under-test\",\"laneFlag\":\"--lane=client\",\"stateConsumers\":[\"doc-inject.js\",\"ctxroute-reset.js\",\"turn-count.js\"],\"settingsPath\":\"/s/settings.json\",\"optIns\":{\"wrapUp\":true}}")
}

fn arr(list: Vec<JsValue>) -> JsValue {
    JsValue::Array(list)
}

#[test]
fn plan_and_manifest_equal_node() {
    let mut j = judge();
    let real = node_file("wiring.json");
    let fictional = node_file("test/fixtures/wiring-fictional.json");
    let m = machine();
    let c0 = |key: &str, val: Option<JsValue>| set(&real, &["consumers", "6", key], val);
    let manifests = vec![
        real.clone(), fictional.clone(), case("null"), case("[]"),
        set(&real, &["transport"], None), set(&real, &["transport"], Some(case("5"))), set(&real, &["transport", "kind"], Some(s("ws"))),
        set(&real, &["transport", "statusMessage"], Some(s(""))), set(&real, &["transport", "statusMessage"], Some(s("ctx"))),
        set(&real, &["transport", "port"], Some(case("1"))), set(&set(&real, &["transport", "kind"], Some(s("command"))), &["transport", "statusMessage"], Some(s("cmd"))),
        set(&real, &["stateLane"], Some(s("files"))), set(&real, &["stateLane"], Some(s("x"))), set(&real, &["bounds"], None),
        set(&real, &["bounds", "gateHookTimeoutSeconds"], Some(case("61"))), set(&real, &["bounds", "gateHookTimeoutSeconds"], Some(case("0.5"))),
        set(&real, &["bounds", "gateHookTimeoutSeconds"], Some(case("1"))), set(&real, &["consumers"], Some(case("[]"))),
        set(&real, &["consumers", "1"], Some(case("5"))), set(&real, &["consumers", "1", "event"], Some(s("SessionStart"))),
        set(&real, &["consumers", "1", "module"], Some(s("/abs/x.js"))), set(&real, &["consumers", "1", "module"], Some(s("a\\b.js"))),
        set(&real, &["consumers", "1", "module"], Some(s("../up.js"))), set(&real, &["consumers", "1", "module"], Some(s("C:x.js"))),
        set(&real, &["consumers", "1", "event"], Some(s("Nope"))), set(&real, &["consumers", "1", "matcher"], Some(s(""))),
        set(&real, &["consumers", "1", "matcher"], Some(s("Bash"))), set(&real, &["consumers", "1", "args"], Some(case("[\"{x}\"]"))),
        set(&real, &["consumers", "1", "args"], Some(case("[\"{settings}\",\"a\"]"))), set(&real, &["consumers", "1", "args"], Some(case("[\"\"]"))),
        set(&real, &["consumers", "1", "framed"], Some(s("yes"))), set(&real, &["consumers", "1", "timeout"], None),
        set(&real, &["consumers", "1", "timeout"], Some(case("2.5"))), c0("timeout", Some(case("5"))), c0("args", Some(case("[\"a\"]"))),
        set(&real, &["consumers", "12", "optIn"], Some(s("nope"))), set(&real, &["consumers", "12", "optIn"], Some(case("3"))),
    ];
    let machines = vec![
        m.clone(), set(&m, &["afterFrames"], Some(case("0"))), set(&m, &["afterFrames"], None), set(&m, &["afterFrames"], Some(case("1.5"))),
        set(&m, &["optIns"], Some(case("{\"wrapUp\":false}"))), set(&m, &["optIns"], None), set(&m, &["frames"], Some(case("0"))),
        set(&m, &["root"], Some(s(""))), set(&m, &["laneFlag"], None), set(&m, &["stateConsumers"], Some(case("5"))), set(&m, &["settingsPath"], None),
        set(&m, &["host"], Some(s(""))), set(&m, &["port"], Some(case("70000"))), set(&m, &["routePath"], Some(s("route-under-test"))),
        set(&m, &["routePath"], Some(s("/p?x"))), set(&m, &["endpoints"], Some(case("[{\"host\":\"a\",\"port\":1},{\"host\":\"b\",\"port\":2}]"))), case("null"),
    ];
    for man in &manifests {
        for mc in &machines {
            let mine = wire(plan::plan(man, mc), arr);
            j.check("plan", "plan", vec![man.clone(), mc.clone()], mine);
        }
        j.check("plan", "gateBound", vec![man.clone()], wire(manifest::gate_bound(man), JsValue::Number));
        j.check("plan", "gateTransport", vec![man.clone()], manifest::gate_transport(man));
    }
    j.floor("plan", 40);
    j.floor("gateBound", 4);
    j.floor("gateTransport", 6);
    for d in ["{\"a\":{\"command\":60,\"http\":600},\"b\":{\"command\":\"x\",\"http\":30}}", "{}", "null", "{\"a\":{\"http\":-1}}", "5"] {
        j.check("plan", "boundCeiling", vec![case(d)], wire(manifest::bound_ceiling(&case(d)), JsValue::Number));
    }
    j.floor("boundCeiling", 3);
    let decls = plan::plan(&real, &m).expect("real plan");
    let list = arr(decls.clone());
    j.check("plan", "gateFrames", vec![list.clone()], wire(coords::gate_frames(&list), arr));
    for bound in ["60", "10", "0", "\"60\""] {
        j.check("plan", "framesMissingBound", vec![list.clone(), case(bound)], wire(coords::frames_missing_bound(&list, &case(bound)), arr));
    }
    j.floor("framesMissingBound", 3);
}

const DECLS: [&str; 14] = [
    "{\"command\":\"node x --frame 2 --frames 32\"}", "{\"command\":\"node x --frame 2\"}", "{\"url\":\"http://h:1/p?frame=3&frames=8\"}",
    "{\"url\":\"http://h:1/p?frames=8&frame=3\"}", "{\"url\":\"http://h:1/p?frame=3x&frames=8\"}", "{\"command\":\"--frame\\t7 --frames  9\"}",
    "{\"command\":\"x--frame 1 --frames 2\"}", "{\"command\":5,\"url\":\"?frame=1&frames=1\"}", "null", "{}", "{\"command\":\"--frames 4 --frame 1\"}",
    "{\"command\":\"--frame 1a --frame 4 --frames 4\"}", "{\"url\":\"&frame=007&frames=12345678901234567890\"}", "{\"command\":\"--frame 1 --frames 2 ?frame=9\"}",
];

#[test]
fn coordinates_splice_and_segments_equal_node() {
    let mut j = judge();
    for d in DECLS {
        let mine = coords::frame_coordinates_value(&case(d));
        j.check("plan", "frameCoordinates", vec![case(d)], Ok(mine));
    }
    j.floor("frameCoordinates", 6);
    for (t, n) in [("/a/ctxroute/x", "ctxroute"), ("ctxroute-rs", "ctxroute"), ("x ctxroute", "ctxroute"), ("", ""), ("ctxroute_x", "ctxroute"), ("a.ctxroute.b", "ctxroute")] {
        j.check("plan", "mentionsSegment", vec![s(t), s(n)], Ok(JsValue::Bool(coords::mentions_segment(&JsStr::from(t), &JsStr::from(n)))));
    }
    j.floor("mentionsSegment", 2);
    let decls = arr(plan::plan(&node_file("wiring.json"), &machine()).expect("real plan"));
    let settings = [
        "{\"other\":1,\"hooks\":{\"PreToolUse\":[{\"matcher\":\"Bash\",\"hooks\":[{\"type\":\"command\",\"command\":\"guard\"}]},{\"hooks\":[{\"type\":\"http\",\"url\":\"http://127.0.0.1:4319/route-under-test?frame=1&frames=3\"},{\"type\":\"command\",\"command\":\"echo /r/ctxroute is here\"}]}],\"SessionStart\":[{\"hooks\":[{\"type\":\"command\",\"command\":\"node /r/ctxroute/tools/doctor.js\"}]}],\"Stop\":\"bad\",\"Foreign\":[{\"hooks\":[{\"command\":\"ctxroute-rs run\"}]},5,null]},\"tail\":2}",
        "{\"hooks\":{}}", "{\"hooks\":{\"PreToolUse\":[{\"hooks\":[]}],\"PostToolUse\":[{\"hooks\":[{\"type\":\"command\",\"command\":\"node /r/ctxroute/src/hooks/doc-write-guard.js\"}]}]}}",
        "{\"nohooks\":1}", "[]", "{\"hooks\":[1]}",
        "{\"hooks\":{\"PreToolUse\":[{\"matcher\":\"Bash\",\"hooks\":[{\"type\":\"command\",\"command\":\"node /r/ctxroute/a.js\"},{\"type\":\"command\",\"command\":\"mine\"}]}],\"UserPromptSubmit\":[{\"hooks\":[{\"type\":\"command\",\"command\":\"node /r/ctxroute/src/hooks/turn-count.js\"}]}],\"Later\":[]}}",
        "{\"hooks\":{\"PreToolUse\":[{\"m\":\"Bash\",\"hooks\":[{\"type\":\"http\",\"url\":\"http://x/?frame=2&frames=3\"}]},{\"m\":\"Bash\",\"hooks\":[{\"command\":\"node /r/ctxroute/z\"}]}]}}",
        "{\"hooks\":{\"SessionStart\":[{\"hooks\":[{\"type\":\"command\",\"command\":\"node /r/ctxroute/tools/doctor.js\"},{\"type\":\"command\",\"command\":\"keep\"},{\"type\":\"command\",\"command\":\"node /r/ctxroute/tools/lint-corpus.js\"}]}]}}",
    ];
    let shapes = ["~", "{}", "{\"rootKey\":\"\"}", "{\"matcherKey\":\"m\"}", "{\"entriesKey\":5}"];
    for st in settings {
        for shape in shapes {
            for (root, ds) in [("\"/r/ctxroute\"", decls.clone()), ("\"\"", decls.clone()), ("\"/r/ctxroute\"", case("[]"))] {
                let args = vec![case(st), ds.clone(), case(root), case(shape)];
                let mine = splice::splice(&args[0], &args[1], &args[2], &args[3]);
                j.check("plan", "splice", args, mine);
            }
        }
    }
    j.floor("splice", 12);
}

#[test]
fn dialect_render_and_serialize_equal_node() {
    let mut j = judge();
    let real = node_file("wiring.json");
    let fictional = node_file("test/fixtures/wiring-fictional.json");
    let h = |m: &JsValue, path: &[&str], val: Option<JsValue>| {
        let mut p = vec!["harness"];
        p.extend_from_slice(path);
        set(m, &p, val)
    };
    let manifests = vec![
        real.clone(), fictional.clone(), case("null"), h(&real, &[], None), h(&real, &["name"], Some(s(""))), h(&real, &["format"], Some(s("yaml"))),
        h(&real, &["write"], None), h(&real, &["write", "mode"], Some(s("overwrite"))), h(&fictional, &["write", "reason"], None),
        h(&real, &["events"], Some(case("[]"))), h(&real, &["events"], Some(case("{}"))), h(&real, &["events", "Stop"], Some(s("PreToolUse"))),
        h(&real, &["events", "Stop"], Some(s(""))), h(&real, &["layout"], None), h(&real, &["layout", "container"], Some(case("[]"))),
        h(&real, &["layout", "container"], Some(case("[\"{event}\",\"{event}\"]"))), h(&real, &["layout", "grouping"], Some(s("tree"))),
        h(&real, &["layout", "matcherIn"], Some(s("entry"))), h(&fictional, &["layout", "matcherIn"], Some(s("block"))),
        h(&fictional, &["layout", "matcherIn"], Some(s("x"))), h(&real, &["layout", "entriesKey"], None), h(&real, &["layout", "matcherKey"], Some(case("3"))),
        h(&fictional, &["layout", "eventKey"], None), h(&real, &["layout", "eventKey"], Some(s("e"))), h(&real, &["layout", "fields"], None),
        h(&real, &["layout", "fields", "bogus"], Some(s("b"))), h(&real, &["layout", "fields", "url"], Some(s(""))),
        h(&fictional, &["layout", "fields", "statusMessage"], None), h(&fictional, &["layout", "matcherIn"], Some(s("none"))),
        h(&fictional, &["layout", "container"], Some(case("[\"automation\",\"{event}\"]"))),
        h(&set(&fictional, &["harness", "layout", "container"], Some(case("[\"automation\",\"{event}\"]"))), &["layout", "eventKey"], None),
        h(&real, &["format"], Some(s("toml"))), h(&real, &["layout", "grouping"], Some(s("flat"))),
        h(&h(&real, &["layout", "grouping"], Some(s("flat"))), &["layout", "matcherIn"], Some(s("entry"))), h(&real, &["layout", "container"], Some(case("[\"x\",\"hooks\",\"{event}\"]"))),
    ];
    let decl_sets = [
        arr(plan::plan(&real, &machine()).expect("plan")),
        arr(plan::plan(&set(&real, &["transport", "kind"], Some(s("command"))), &machine()).expect("plan")),
        case("[]"),
        case("[{\"event\":\"Stop\",\"matcher\":null,\"type\":\"command\",\"command\":\"x\",\"timeout\":1}]"),
        case("[{\"event\":\"PreToolUse\",\"matcher\":\"Bash\",\"type\":\"command\",\"command\":\"say \\\"hi\\\"\",\"timeout\":1}]"),
        case("[{\"event\":\"PreToolUse\",\"matcher\":null,\"type\":\"command\",\"command\":\"x\",\"timeout\":1,\"statusMessage\":\"s\"}]"),
    ];
    for man in &manifests {
        let d = dialect::dialect(man);
        j.check("dialect", "dialect", vec![man.clone()], d.clone());
        let Ok(d) = d else { continue };
        j.check("dialect", "spliceObstacle", vec![d.clone()], Ok(dialect::splice_obstacle(&d).map_or(JsValue::Null, |t| s(&t))));
        for ds in &decl_sets {
            let r = render::render(ds, &d);
            j.check("dialect", "render", vec![ds.clone(), d.clone()], r.clone());
            if let Ok(r) = r {
                let doc = r.field("document").clone();
                for format in ["\"json\"", "\"toml\"", "\"ini\""] {
                    let mine = render::serialize(&doc, &case(format)).map(|t| s(&t));
                    j.check("dialect", "serialize", vec![doc.clone(), case(format)], mine);
                }
            }
        }
    }
    j.check("dialect", "render", vec![case("[{\"event\":\"x\"}]"), case("{}")], render::render(&case("[{\"event\":\"x\"}]"), &case("{}")));
    for doc in ["{\"a\":{\"b c\":1}}", "{\"a\":[1]}", "{\"t\":{},\"x\":null}", "{\"n\":1e21,\"b\":true,\"s\":\"tab\\tok\",\"t\":{\"u\":{\"v\":[{\"w\":1}]}}}", "{\"s\":\"bad\\u0001\"}"] {
        j.check("dialect", "serialize", vec![case(doc), s("toml")], render::serialize(&case(doc), &s("toml")).map(|t| s(&t)));
    }
    j.floor("dialect", 28);
    j.floor("spliceObstacle", 3);
    j.floor("render", 10);
    j.floor("serialize", 10);
}
