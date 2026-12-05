//! `ctxroute-category` equals `src/category-pure.js` through the oracle: every declaration form
//! of a generated domain (strings, blanks, negatives, reserved namespaces, flat, grouped, mixed),
//! every identity combination, and admits() on every (declaration, context) pair.

use ctxroute_category::{Facts, Identity, admits, context_facts, declaration_error, groups_of, names_identity, start_error, take_declaration};
use ctxroute_jsvalue::{JsObject, JsStr, JsValue};
use ctxroute_oracle::Oracle;
use ctxroute_oracle::testkit::case;

fn groups_value(g: &Option<Vec<Vec<JsStr>>>) -> JsValue {
    match g {
        None => JsValue::Null,
        Some(groups) => JsValue::Array(groups.iter().map(|g| JsValue::texts(&g)).collect()),
    }
}

fn opt(v: Option<String>) -> JsValue {
    v.map_or(JsValue::Null, |s| JsValue::from(s.as_str()))
}

fn facts_value(f: &Facts) -> JsValue {
    let mut o = JsObject::new();
    o.insert(JsStr::from("categories"), JsValue::texts(&f.categories));
    o.insert(JsStr::from("measured"), JsValue::Array(f.measured.iter().map(|m| JsValue::from(*m)).collect()));
    JsValue::Object(o)
}

const LITERALS: [&str; 14] = ["ops", "dev", " ", "-ops", "--ops", "-", "role:main", "role:subagent", "role:boss", "type:Explore", "type:", "-type:Explore", "depth:1", "\u{a0}ops"];

fn declarations() -> Vec<JsValue> {
    let mut out: Vec<JsValue> = ["null", "3", "\"\"", "\"ops\"", "\"  \"", "[]", "[[]]", "[1]", "[\"a\",[\"b\"]]", "[[\"a\"],[]]", "[[[\"a\"]]]", "{}"]
        .iter()
        .map(|t| case(t))
        .collect();
    let lit = |s: &str| JsValue::from(s);
    for a in LITERALS {
        out.push(lit(a));
        out.push(JsValue::Array(vec![lit(a)]));
        for b in LITERALS.iter().step_by(2) {
            out.push(JsValue::Array(vec![lit(a), lit(b)]));
            out.push(JsValue::Array(vec![JsValue::Array(vec![lit(a)]), JsValue::Array(vec![lit(b), lit("dev")])]));
        }
    }
    out
}

#[test]
fn declaration_functions_equal_node_on_the_generated_domain() {
    let mut o = Oracle::spawn().expect("oracle");
    let decls = declarations();
    assert!(decls.len() > 200, "anti-vacuity");
    for d in &decls {
        let a = [d.clone()];
        assert_eq!(groups_value(&groups_of(d)), o.call("category.groupsOf", &a).expect("call"), "groupsOf {d:?}");
        assert_eq!(opt(declaration_error(d)), o.call("category.declarationError", &a).expect("call"), "declarationError {d:?}");
        let take = take_declaration(d);
        let node_take = o.call("category.takeDeclaration", &a).expect("call");
        assert_eq!(if take.is_none() { JsValue::Undefined } else { groups_value(&take) }, node_take, "takeDeclaration {d:?}");
        assert_eq!(opt(start_error(d)), o.call("category.startError", &a).expect("call"), "startError {d:?}");
        if let Some(g) = &take {
            let node = o.call("category.namesIdentity", &[groups_value(&take)]).expect("call");
            assert_eq!(JsValue::Bool(names_identity(g)), node, "namesIdentity {d:?}");
        }
    }
}

#[test]
fn category_store_state_equals_node() {
    let mut o = Oracle::spawn().expect("oracle");
    let lists = ["null", "3", "\"ops\"", "{}", "[]", "[\"ops\",\" \",\"dev\",\"ops\",7,null,\"\\u00a0\",\"-x\"]", "[\"b\",\"a\",\"b\"]", "[[\"ops\"]]"];
    let states = ["null", "3", "[]", "{}", "{\"categories\":\"ops\"}", "{\"categories\":[\"ops\",\"\",\"ops\",1]}", "{\"categories\":[],\"x\":1}"];
    for t in lists {
        let v = case(t);
        assert_eq!(ctxroute_category::with_categories(&v), o.call("categoryStore.withCategories", &[v.clone()]).expect("call"), "withCategories {t}");
    }
    for t in states {
        let v = case(t);
        let rust = JsValue::Array(ctxroute_category::categories_of(&v).into_iter().map(JsValue::String).collect());
        assert_eq!(rust, o.call("categoryStore.categoriesOf", &[v.clone()]).expect("call"), "categoriesOf {t}");
    }
}

#[test]
fn context_facts_and_admits_equal_node_on_every_pair() {
    let mut o = Oracle::spawn().expect("oracle");
    let identities: Vec<Option<Identity>> = vec![
        None,
        Some(Identity { id_field: Some("agent_id".into()), type_field: Some("agent_type".into()), sends_agent_id: true }),
        Some(Identity { id_field: Some("agent_id".into()), type_field: None, sends_agent_id: false }),
        Some(Identity { id_field: Some(" ".into()), type_field: Some("agent_type".into()), sends_agent_id: true }),
    ];
    let payloads = ["{}", "{\"agent_id\":\"a1\"}", "{\"agent_id\":\"a1\",\"agent_type\":\"Explore\"}", "{\"agent_id\":\" \"}", "{\"agent_id\":3,\"agent_type\":\"x\"}"];
    let declared = ["[]", "[\"ops\",\"ops\",\"-x\",\"role:main\",\" \",7]", "[\"dev\"]"];
    let groups: Vec<Vec<Vec<JsStr>>> = declarations().iter().filter_map(take_declaration).collect();
    assert!(groups.len() > 50, "anti-vacuity");
    let mut pairs = 0;
    for id in &identities {
        let id_value = id.as_ref().map_or(JsValue::Undefined, |i| {
            let mut m = JsObject::new();
            i.id_field.iter().for_each(|f| m.insert("idField".into(), JsValue::String(f.clone())));
            i.type_field.iter().for_each(|f| m.insert("typeField".into(), JsValue::String(f.clone())));
            m.insert("sendsAgentId".into(), JsValue::Bool(i.sends_agent_id));
            JsValue::Object(m)
        });
        for p in payloads {
            for d in declared {
                let dv = case(d);
                let facts = context_facts(dv.items(), &case(p), id.as_ref());
                let node = o.call("category.contextFacts", &[dv.clone(), case(p), id_value.clone()]).expect("call");
                assert_eq!(facts_value(&facts), node, "contextFacts {d} {p}");
                for g in &groups {
                    let node = o.call("category.admits", &[groups_value(&Some(g.clone())), facts_value(&facts)]).expect("call");
                    assert_eq!(JsValue::Bool(admits(g, Some(&facts))), node, "admits {g:?} {facts:?}");
                    pairs += 1;
                }
            }
        }
    }
    assert!(pairs > 1000, "anti-vacuity: {pairs}");
}
