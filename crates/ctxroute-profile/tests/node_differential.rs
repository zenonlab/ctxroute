//! `ctxroute-profile` equals Node: the three modules' exported data byte for byte, and the two
//! derivations on generated shell commands (every separator, quote, whitespace and boundary).

use ctxroute_jsvalue::{JsStr, JsValue};
use ctxroute_oracle::{Oracle, assert_same};
use ctxroute_profile::{command_cwd_candidates, command_path_candidates, derived_candidates, derived_value, harness_profile_value, routes_value};

#[test]
fn exported_tables_equal_node() {
    let mut o = Oracle::spawn().expect("oracle");
    assert_same!(harness_profile_value(), o.call("profile.harness", &[]).expect("call"), "harness-profile.js");
    assert_same!(derived_value(), o.call("profile.derived", &[]).expect("call"), "derived-observables.js");
    assert_same!(routes_value(), o.call("profile.routes", &[]).expect("call"), "protocol-routes-pure.js");
}

const HEADS: [&str; 12] = ["cd", "abcd", "x_cd", "-cd", "(cd", "CD", "cd\t", "cd\u{a0}", "cd\u{2028}", "ccd", "cdd", "c d"];
const DIRS: [&str; 8] = ["/w/p", "\"/w p\"", "'/w'", "\"/w\"x", "", "a&b", "~/Desktop/ctx\u{e9}", "/w;"];
const TAILS: [&str; 10] = [" && ls -la", "&&ls", " ; node x.js", " & ls", "\" && ls", "  &&  ", " && a && b; c", " |ls", ";", " && \u{3000}x\ty  "];

#[test]
fn derivations_equal_node_on_generated_commands() {
    let mut o = Oracle::spawn().expect("oracle");
    let mut cases = 0;
    let mut found = 0;
    for prefix in ["", "echo hi; ", "git status && "] {
        for head in HEADS {
            for dir in DIRS {
                for tail in TAILS {
                    let text = format!("{prefix}{head} {dir}{tail}");
                    let command = JsStr::from(text.as_str());
                    let node = o.call("profile.derive", &[JsValue::String(command.clone())]).expect("call");
                    let list = |v: Vec<JsStr>| JsValue::Array(v.into_iter().map(JsValue::String).collect());
                    let cwd = command_cwd_candidates(&command);
                    found += usize::from(!cwd.is_empty());
                    assert_same!(list(cwd), node.field("cwd").clone(), "cwd of {text:?}");
                    assert_same!(list(command_path_candidates(&command)), node.field("paths").clone(), "paths of {text:?}");
                    assert_same!(list(derived_candidates(&command)), node.field("all").clone(), "all of {text:?}");
                    cases += 1;
                }
            }
        }
    }
    assert_eq!(cases, 2880, "anti-vacuity");
    assert!(found > 200 && found < cases, "both outcomes exercised: {found} of {cases}");
}
