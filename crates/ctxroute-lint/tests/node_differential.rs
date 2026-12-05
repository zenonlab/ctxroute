//! The fleet audits equal Node's `src/lint.js`, `src/collisions.js`, `src/docfacts.js` and
//! `src/scope-reach-pure.js`: a generated rule set crossed pair by pair, fleet states with every
//! finding kind, AUTO blocks present, absent and stale, and transcripts with decoy names. Floors
//! of distinct answers per function. Declared out of the grid (D26): a non-object declaration, on
//! which Node throws a TypeError and Rust reads `{}`; a declaration always comes from the parser.

use ctxroute_jsvalue::JsValue;
use ctxroute_lint::{collisions, docfacts, fleet, reach};
use ctxroute_oracle::testkit::{Judge, case};

fn s(t: &str) -> JsValue {
    JsValue::from(t)
}

fn arr(list: Vec<JsValue>) -> JsValue {
    JsValue::Array(list)
}

fn check(j: &mut Judge, module: &str, name: &str, args: Vec<JsValue>, mine: JsValue) {
    let mut call = vec![s(module), s(name)];
    call.extend(args);
    j.check("lint.fn", name, call, Ok(mine));
}

fn rules() -> Vec<JsValue> {
    let patterns = ["src/", "src/hooks/", "SRC\\Hooks\\gate.js", "src/hooks/gate.js", "gate.js", "docs/", "docs/mcp/x.md", "tools/doctor.js", "doctor", "", "src/hooks/"];
    let scopes = ["~", "[]", "[\"Bash\"]", "[\"bash\",\"Write\"]", "[\"Edit\"]"];
    let excludes = ["~", "[\"hooks\"]", "[\"GATE\"]", "[]"];
    let mut out = Vec::new();
    for (i, p) in patterns.iter().enumerate() {
        let mut fields = vec![format!("\"pattern\":\"{}\"", p.replace('\\', "\\\\")), format!("\"doc\":\"d{}\"", i % 7)];
        let scope = scopes[i % scopes.len()];
        if scope != "~" {
            fields.push(format!("\"scope\":{scope}"));
        }
        let exclude = excludes[i % excludes.len()];
        if exclude != "~" {
            fields.push(format!("\"exclude\":{exclude}"));
        }
        out.push(case(&format!("{{{}}}", fields.join(","))));
    }
    out.push(case("{\"pattern\":null,\"doc\":\"n\"}"));
    out.push(case("{\"pattern\":\"src/hooks/gate.js\",\"doc\":\"d3\",\"scope\":[\"edit\"]}"));
    out
}

#[test]
fn collisions_and_reach_equal_node() {
    let mut j = Judge::spawn();
    let list = rules();
    check(&mut j, "collisions", "findCollisions", vec![arr(list.clone())], arr(collisions::find_collisions(&list)));
    let pairs: Vec<(&JsValue, &JsValue)> = list.iter().flat_map(|a| list.iter().map(move |b| (a, b))).take(60).collect();
    for (a, b) in pairs {
        let (pa, pb) = (a.field("pattern").clone(), b.field("pattern").clone());
        check(&mut j, "collisions", "isContained", vec![pa.clone(), pb.clone()], JsValue::Bool(collisions::is_contained(&pa, &pb)));
        check(&mut j, "collisions", "scopesOverlap", vec![a.clone(), b.clone()], JsValue::Bool(collisions::scopes_overlap(a, b)));
        check(&mut j, "collisions", "excludeNeutralizes", vec![a.clone(), b.clone()], JsValue::Bool(collisions::exclude_neutralizes(a, b)));
    }
    for p in ["\"A\\\\B/\"", "null", "5", "\"x\""] {
        check(&mut j, "collisions", "norm", vec![case(p)], JsValue::String(collisions::norm(&case(p))));
        check(&mut j, "collisions", "isFolderPattern", vec![case(p)], JsValue::Bool(collisions::is_folder_pattern(&case(p))));
        check(&mut j, "reach", "norm", vec![case(p)], JsValue::String(reach::norm(&case(p))));
    }
    j.floor("isContained", 2);
    j.floor("scopesOverlap", 2);
    j.floor("excludeNeutralizes", 2);
    for scope in ["[\"a\",[\"b\",\"\",5],\"\",[[\"c\"]]]", "\"x\"", "null", "[]"] {
        check(&mut j, "reach", "patterns", vec![case(scope)], JsValue::texts(&reach::patterns(&case(scope))));
    }
    let transcripts = [
        "{\"type\":\"tool_use\",\"id\":\"1\",\"name\":\"Bash\"} {\"type\":\"tool_use\",\"name\":\"mcp__ssh__ssh_exec\"} {\"name\":\"Skill\"} {\"type\":\"tool_use\",\"name\":\"Bash\"}",
        "{\"type\":\"tool_use\",\"input\":{\"x\":\"y\"},\"name\":\"9bad\"} \"name\":\"Late\"",
        "5",
        "\"type\":\"tool_use\"",
    ];
    for t in transcripts {
        let v = if t == "5" { case(t) } else { s(t) };
        check(&mut j, "reach", "toolNamesFrom", vec![v.clone()], JsValue::texts(&reach::tool_names_from(&v)));
    }
    let far = format!("{{\"type\":\"tool_use\",\"pad\":\"{}\",\"name\":\"TooFar\"}}", "x".repeat(400));
    check(&mut j, "reach", "toolNamesFrom", vec![s(&far)], JsValue::texts(&reach::tool_names_from(&s(&far))));
    j.floor("toolNamesFrom", 3);
    for (m, t) in [("bash", "Bash"), ("", "Bash"), ("ssh\\", "mcp__ssh__ssh_exec"), ("x", "Bash")] {
        check(&mut j, "reach", "collides", vec![s(m), s(t)], JsValue::Bool(reach::collides(&s(m), &s(t))));
    }
    j.floor("collides", 2);
}

#[test]
fn docfacts_equal_node() {
    let mut j = Judge::spawn();
    let texts = [
        "intro\n<!-- AUTO:words -->\n`a` \u{b7} `b`\n<!-- /AUTO -->\ntail",
        "<!-- AUTO:words -->stale<!-- /AUTO --> and <!-- AUTO:bound -->  9  <!-- /AUTO -->",
        "<!-- AUTO:words --> no closer",
        "nothing here",
    ];
    let facts = ["[{\"name\":\"words\",\"content\":\"`a` \u{b7} `b`\"},{\"name\":\"bound\",\"content\":\" 9 \"}]", "[]", "null", "[{\"name\":5,\"content\":null}]"];
    for t in texts {
        for f in facts {
            check(&mut j, "docfacts", "verify", vec![s(t), case(f)], docfacts::verify(&s(t), &case(f)));
            check(&mut j, "docfacts", "regenerate", vec![s(t), case(f)], JsValue::String(docfacts::regenerate(&s(t), &case(f))));
        }
        for name in ["\"words\"", "\"bound\"", "5"] {
            let (found, content) = docfacts::extract(&s(t), &case(name));
            let mine = ctxroute_jsvalue::object(vec![("found", JsValue::Bool(found)), ("content", JsValue::String(content))]);
            check(&mut j, "docfacts", "extract", vec![s(t), case(name)], mine);
            check(&mut j, "docfacts", "rewrite", vec![s(t), case(name), s(" new ")], JsValue::String(docfacts::rewrite(&s(t), &case(name), &s(" new "))));
        }
    }
    check(&mut j, "docfacts", "OPENER", vec![s("x")], JsValue::String(docfacts::opener(&s("x"))));
    for w in ["[\"a\",5,null]", "[]", "\"x\""] {
        check(&mut j, "docfacts", "wordList", vec![case(w)], s(&docfacts::word_list(&case(w))));
    }
    j.floor("verify", 5);
    j.floor("regenerate", 4);
    j.floor("extract", 3);
}

#[test]
fn fleet_lint_equals_node() {
    let mut j = Judge::spawn();
    let state = "{\"docs\":[{\"filePath\":\"a.md\",\"declaration\":{\"match\":[\"x/\"],\"mode\":\"bogus\"}},{\"filePath\":\"b.md\",\"declaration\":{\"match\":\"ctxroute/src/x.js\",\"rules\":[{\"pattern\":\"Proj\\\\lib\\\\y\"},null,{\"pattern\":5}]},\"tagSourceEnDur\":true},null,{\"filePath\":7},{\"filePath\":\"c.md\"}],\"ghostDocs\":[\"gone.md\"],\"projectRoots\":[\"CtxRoute\",\"proj\",4],\"mcpServers\":[\"ssh\",\"infra\",\"odd\"],\"documentedServers\":[\"ssh\"],\"declaredServers\":[\"infra\"]}";
    let states = [state, "{}", "null", "{\"docs\":[{\"filePath\":\"e.md\",\"declaration\":{\"match\":[\"a/b/c\"]}}],\"projectRoots\":[\"a\",\"b\"]}"];
    for st in states {
        let findings = arr(fleet::analyze(&case(st)));
        check(&mut j, "lint", "analyze", vec![case(st)], findings.clone());
        for level in ["\"error\"", "\"warn\"", "\"info\"", "\"off\"", "\"loud\"", "~"] {
            check(&mut j, "lint", "applyFilter", vec![findings.clone(), case(level)], arr(fleet::apply_filter(&findings, &case(level))));
        }
        check(&mut j, "lint", "shouldScream", vec![findings.clone()], JsValue::Bool(fleet::should_scream(&findings)));
    }
    let odd = case("[{\"level\":\"panic\",\"code\":\"x\"},null,{\"level\":\"info\"},{\"level\":\"warn\"},{\"level\":\"error\"}]");
    for level in ["\"error\"", "\"warn\"", "\"info\"", "\"off\"", "\"loud\""] {
        check(&mut j, "lint", "applyFilter", vec![odd.clone(), case(level)], arr(fleet::apply_filter(&odd, &case(level))));
    }
    for (decl, roots) in [("{\"match\":\"a/ctx/b\"}", "[\"CTX\"]"), ("null", "[\"x\"]"), ("{\"match\":[\"ctx\"],\"rules\":[{\"pattern\":\"q/ctx\"}]}", "[\"ctx\",\"q\"]")] {
        let mine = arr(fleet::anchored_patterns(&case(decl), &case(roots)).into_iter().map(|(p, r)| ctxroute_jsvalue::object(vec![("pattern", JsValue::String(p)), ("root", JsValue::String(r))])).collect());
        check(&mut j, "lint", "anchoredPatterns", vec![case(decl), case(roots)], mine);
    }
    j.floor("analyze", 3);
    j.floor("applyFilter", 6);
    j.floor("anchoredPatterns", 2);
}
