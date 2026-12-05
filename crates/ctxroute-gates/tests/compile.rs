//! G4 seen RED on a unit over budget, on an empty record, on an incomplete run and on a slow
//! rebuild; green on fast ones. Cargo's JSON artifact lines (both package id forms, fresh or
//! rebuilt) and the record's text round-trip.

use std::collections::BTreeMap;

use ctxroute_gates::compile::{Artifact, INCREMENTAL_BUDGET_S, UNIT_BUDGET_S, check_incremental, check_record, parse_artifact, parse_record, render_record};

const NEW_ID: &str = r#"{"reason":"compiler-artifact","package_id":"path+file:///C:/w/crates/ctxroute-cost#0.0.0","manifest_path":"C:\\w\\crates\\ctxroute-cost\\Cargo.toml","target":{"kind":["lib"],"crate_types":["lib"],"name":"ctxroute_cost","src_path":"C:\\w\\crates\\ctxroute-cost\\src\\lib.rs","edition":"2024","doc":true,"doctest":true,"test":true},"profile":{"opt_level":"0"},"features":[],"filenames":[],"executable":null,"fresh":false}"#;
const OLD_ID: &str = r#"{"reason":"compiler-artifact","package_id":"ctxroute-hooks 0.0.0 (path+file:///w/crates/ctxroute-hooks)","target":{"kind":["bin"],"crate_types":["bin"],"name":"ctxroute-hook","src_path":"/w/src/main.rs"},"fresh":true}"#;

#[test]
fn g4_reads_cargo_artifacts() {
    assert_eq!(parse_artifact(NEW_ID), Some(Artifact { key: "ctxroute-cost lib ctxroute_cost".into(), fresh: false }));
    assert_eq!(parse_artifact(OLD_ID), Some(Artifact { key: "ctxroute-hooks bin ctxroute-hook".into(), fresh: true }));
    assert_eq!(parse_artifact(r#"{"reason":"build-finished","success":true}"#), None);
    assert_eq!(parse_artifact("not json"), None);
}

#[test]
fn g4_record_round_trips_and_judges() {
    let record: BTreeMap<String, f64> = [("a lib a".to_string(), 1.25), ("b bin b".to_string(), 0.5)].into_iter().collect();
    assert_eq!(parse_record(&render_record(&record)), record);
    assert!(check_record(&record, true).passed());
    assert!(!check_record(&record, false).passed(), "an incomplete run is never green");
    assert!(!check_record(&BTreeMap::new(), true).passed(), "examined nothing must be red");
    let slow: BTreeMap<String, f64> = [("c lib c".to_string(), UNIT_BUDGET_S + 0.01)].into_iter().collect();
    assert!(!check_record(&slow, true).passed());
}

#[test]
fn g4_incremental_red_over_budget() {
    assert!(check_incremental(INCREMENTAL_BUDGET_S - 0.5).passed());
    assert!(!check_incremental(INCREMENTAL_BUDGET_S + 0.01).passed());
}
