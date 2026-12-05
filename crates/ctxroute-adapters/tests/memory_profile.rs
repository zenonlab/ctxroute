//! Heap held per stage of loading a file corpus (raw texts, parsed declarations and bodies,
//! ordered rules, compiled set, automaton), counted by `ctxroute_sys::alloc::Counting`. Prints a
//! `MEMORY:` line. Reads `CTXROUTE_MEMORY_CORPUS` (a real corpus directory); SKIPPED without it.

use ctxroute_jsops::prop;
use ctxroute_jsvalue::{JsValue, object};
use ctxroute_sys::alloc::{Counting, live_blocks, live_bytes};

#[global_allocator]
static A: Counting = Counting;

fn mib(b: isize) -> f64 {
    b as f64 / 1_048_576.0
}

#[test]
fn heap_per_stage() {
    let Ok(root) = std::env::var("CTXROUTE_MEMORY_CORPUS") else {
        println!("SKIPPED: CTXROUTE_MEMORY_CORPUS not set");
        return;
    };
    let start = live_bytes();
    let corpus = ctxroute_corpus::walk(&root, "docs/", &mut Vec::new()).unwrap();
    let units: usize = corpus.iter().map(|d| prop(d, &"text".into()).as_str().map_or(0, |s| s.units().len())).sum::<usize>();
    let t1 = live_bytes();
    let b1 = live_blocks();
    let parsed: Vec<_> = corpus.iter().map(|d| ctxroute_frontmatter::parse(&prop(d, &"text".into()))).collect();
    let t2 = live_bytes();
    println!("MEMORY: parse holds {} allocations", live_blocks() - b1);
    let body_units: usize = parsed.iter().map(|p| p.body.units().len()).sum::<usize>();
    let decl_keys: usize = parsed.iter().map(|p| p.data.len()).sum::<usize>();
    println!("MEMORY: bodies {:.1} M units ({:.1} MiB of data), {decl_keys} frontmatter keys", body_units as f64 / 1e6, body_units as f64 * 2.0 / 1_048_576.0);
    let valid: Vec<JsValue> = corpus
        .iter()
        .zip(&parsed)
        .filter(|(_, p)| ctxroute_frontmatter::validate(&p.data).is_empty())
        .map(|(d, p)| object(vec![("doc", prop(d, &"doc".into())), ("data", JsValue::Object(p.data.clone()))]))
        .collect();
    let rules = ctxroute_sources::loader::rules_from_valid(&JsValue::Array(valid), &JsValue::Undefined);
    let n_rules = rules.len();
    let t3 = live_bytes();
    let set = ctxroute_match::RuleSet::compile(&JsValue::Array(rules));
    let t4 = live_bytes();
    let _ = set.select(&object(vec![("toolName", "Read".into()), ("toolInput", object(vec![("file_path", "x".into())]))]));
    let t5 = live_bytes();
    println!(
        "MEMORY: {} docs, {:.1} M UTF-16 units, {n_rules} rules | texts {:.1} MiB, parsed {:.1}, rules {:.1}, compiled {:.1}, automaton {:.1}, total {:.1} MiB",
        corpus.len(),
        units as f64 / 1e6,
        mib(t1 - start),
        mib(t2 - t1),
        mib(t3 - t2),
        mib(t4 - t3),
        mib(t5 - t4),
        mib(t5 - start)
    );
}
