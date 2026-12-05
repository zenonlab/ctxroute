//! The journals' decisions equal Node's `src/log-pure.js`, `src/log-journals-pure.js` and
//! `src/lifecycle-log-pure.js`: the logging setting over valid, unknown and out-of-bound keys,
//! the line format over every value kind, rotation plans for every generation count, the
//! journal registry, and the lifecycle predicates around their thresholds.

use ctxroute_jsvalue::{JsValue, object};
use ctxroute_log::{journals, lifecycle, settings};
use ctxroute_oracle::testkit::{Judge, case};

fn s(t: &str) -> JsValue {
    JsValue::from(t)
}

fn opt(v: Option<ctxroute_jsvalue::JsStr>) -> JsValue {
    v.map_or(JsValue::Null, JsValue::String)
}

fn check(j: &mut Judge, module: &str, name: &str, args: Vec<JsValue>, mine: JsValue) {
    let mut call = vec![s(module), s(name)];
    call.extend(args);
    j.check("log.fn", name, call, Ok(mine));
}

#[test]
fn settings_format_and_rotation_equal_node() {
    let mut j = Judge::spawn();
    let configs = [
        "~", "null", "0", "\"x\"", "{}", "[]", "{\"logging\":null}", "{\"logging\":5}", "{\"logging\":[]}", "{\"logging\":{}}",
        "{\"logging\":{\"level\":\"debug\"}}", "{\"logging\":{\"level\":\"info\"}}", "{\"logging\":{\"level\":null}}", "{\"logging\":{\"note\":\"x\",\"keptFiles\":10}}",
        "{\"logging\":{\"keptFiles\":0}}", "{\"logging\":{\"keptFiles\":11}}", "{\"logging\":{\"keptFiles\":2.5}}", "{\"logging\":{\"maxBytes\":16384}}",
        "{\"logging\":{\"maxBytes\":16383}}", "{\"logging\":{\"maxBytes\":8388608}}", "{\"logging\":{\"maxBytes\":8388609}}", "{\"logging\":{\"maxBytes\":\"20000\"}}",
        "{\"logging\":{\"verbose\":true}}", "{\"logging\":{\"level\":\"error\",\"maxBytes\":65536,\"keptFiles\":3}}", "{\"logging\":{\"level\":\"debug\",\"bogus\":1}}",
    ];
    for c in configs {
        check(&mut j, "log", "resolveLogging", vec![case(c)], settings::resolve_logging(&case(c)));
    }
    j.floor("resolveLogging", 14);
    for level in ["\"error\"", "\"debug\"", "~", "5"] {
        for sev in ["\"event\"", "\"error\"", "\"debug\"", "\"other\"", "~"] {
            check(&mut j, "log", "admits", vec![case(level), case(sev)], JsValue::Bool(settings::admits(&case(level), &case(sev))));
        }
    }
    j.floor("admits", 2);
    for v in ["\"a\\r\\n\\nb\\rc\"", "\"\\n\"", "5", "null", "~", "true", "[1,[2,3]]", "{\"a\":1}", "\"plain\"", "-0"] {
        check(&mut j, "log", "oneLine", vec![case(v)], JsValue::String(settings::one_line(&case(v))));
    }
    j.floor("oneLine", 8);
    let records = [
        "{\"at\":\"2026-11-26T00:00:00Z\",\"event\":\"start\",\"vocabulary\":[\"start\"],\"fields\":{\"pid\":42,\"why\":\"a\\nb\",\"skip\":null,\"gone\":null,\"arr\":[1,2],\"obj\":{}}}",
        "{\"at\":\"t\",\"event\":\"start\",\"vocabulary\":[\"stop\"]}", "{\"at\":\"\",\"event\":\"start\",\"vocabulary\":[\"start\"]}", "{\"at\":5,\"event\":\"start\",\"vocabulary\":[\"start\"]}",
        "{\"at\":\"t\\r\\nx\",\"event\":5,\"vocabulary\":[5],\"fields\":[\"a\",null,\"b\"]}", "{\"at\":\"t\",\"event\":\"e\",\"vocabulary\":\"e\"}", "{\"at\":\"t\",\"event\":\"e\",\"vocabulary\":[\"e\"],\"fields\":\"xyz\"}",
        "null", "~", "{\"at\":\"t\",\"vocabulary\":[null]}",
    ];
    for r in records {
        check(&mut j, "log", "formatRecord", vec![case(r)], opt(settings::format_record(&case(r))));
    }
    j.floor("formatRecord", 4);
    for r in ["{\"sizeBytes\":10,\"maxBytes\":10}", "{\"sizeBytes\":9,\"maxBytes\":10}", "{\"sizeBytes\":\"11\",\"maxBytes\":\"10\"}", "{\"maxBytes\":0,\"sizeBytes\":5}", "{\"sizeBytes\":null,\"maxBytes\":1}", "{\"sizeBytes\":5}", "null"] {
        check(&mut j, "log", "shouldRotate", vec![case(r)], JsValue::Bool(settings::should_rotate(&case(r))));
    }
    j.floor("shouldRotate", 2);
    for k in ["1", "2", "3", "5", "9", "10", "0", "11", "2.5", "\"4\"", "null", "~", "\"x\""] {
        check(&mut j, "log", "rotationPlan", vec![case(k)], settings::rotation_plan(&case(k)));
    }
    j.floor("rotationPlan", 7);
    check(&mut j, "log", "DEFAULTS", vec![], settings::defaults_value());
    check(&mut j, "log", "BOUNDS", vec![], settings::bounds_value());
}

#[test]
fn journals_and_lifecycle_equal_node() {
    let mut j = Judge::spawn();
    check(&mut j, "journals", "journals", vec![], journals::journals());
    let (files, bytes) = journals::worst_case();
    check(&mut j, "journals", "worstCase", vec![], object(vec![("files", JsValue::Number(files)), ("bytes", JsValue::Number(bytes))]));
    for name in ["\"daemon\"", "\"hooks\"", "\"other\"", "[\"daemon\"]", "~", "\"toString\""] {
        check(&mut j, "journals", "journalOf", vec![case(name)], journals::journal_of(&case(name)).unwrap_or(JsValue::Null));
        for event in ["\"start\"", "\"request\"", "\"hook-error\"", "\"cost-crossed\"", "\"nope\"", "5", "\"constructor\""] {
            let mine = journals::severity_of(&case(name), &case(event)).unwrap_or(JsValue::Null);
            check(&mut j, "journals", "severityOf", vec![case(name), case(event)], mine);
        }
    }
    j.floor("severityOf", 4);
    for input in ["{\"elapsedMs\":1000}", "{\"elapsedMs\":999}", "{\"elapsedMs\":5,\"thresholdMs\":5}", "{\"elapsedMs\":5,\"thresholdMs\":0}", "{\"elapsedMs\":\"x\"}", "{\"elapsedMs\":1e9,\"thresholdMs\":null}", "null"] {
        check(&mut j, "lifecycle", "isStall", vec![case(input)], JsValue::Bool(lifecycle::is_stall(&case(input))));
        let loop_input = input.replace("elapsedMs", "loopMaxMs");
        check(&mut j, "lifecycle", "isLoopBlock", vec![case(&loop_input)], JsValue::Bool(lifecycle::is_loop_block(&case(&loop_input))));
    }
    j.floor("isStall", 2);
    j.floor("isLoopBlock", 2);
    for (nanos, count) in [("1500000", "1"), ("2500000", "3"), ("-500000", "1"), ("-1500000", "1"), ("499999.99", "1"), ("\"7e6\"", "\"2\""), ("1e6", "0"), ("1e6", "-1"), ("\"x\"", "1"), ("1e6", "\"x\""), ("null", "1"), ("-400000", "1")] {
        let mine = JsValue::from(lifecycle::loop_field_ms(&case(nanos), &case(count)));
        check(&mut j, "lifecycle", "loopFieldMs", vec![case(nanos), case(count)], mine);
    }
    j.floor("loopFieldMs", 6);
    for input in ["{\"at\":\"t\",\"event\":\"start\",\"fields\":{\"pid\":1}}", "{\"at\":\"t\",\"event\":\"request\"}", "{\"at\":\"t\",\"event\":\"socket-cut\",\"fields\":{\"inFlight\":true}}", "null"] {
        check(&mut j, "lifecycle", "formatEvent", vec![case(input)], opt(lifecycle::format_event(&case(input))));
    }
    for (err, pid) in [("{\"code\":\"EADDRINUSE\",\"rendezvous\":\"unlink\",\"unlinkCode\":\"EPERM\"}", "12"), ("null", "~"), ("\"x\"", "1")] {
        check(&mut j, "lifecycle", "rendezvousRefusal", vec![case(err), case(pid)], lifecycle::rendezvous_refusal(&case(err), &case(pid)));
    }
    let cuts = [
        "{\"requests\":2,\"answered\":1}", "{\"requests\":1,\"answered\":1}", "{\"requests\":1,\"answered\":1,\"unreadBytes\":12}", "{\"unreadBytes\":0,\"errorCode\":\"\"}",
        "{\"errorCode\":\"ECONNRESET\"}", "{\"threw\":\"boom\",\"unreadBytes\":-3}", "{\"requests\":\"3\",\"answered\":\"10\"}", "null", "{\"errorCode\":5}",
    ];
    for c in cuts {
        check(&mut j, "lifecycle", "socketCut", vec![case(c)], lifecycle::socket_cut(&case(c)).unwrap_or(JsValue::Null));
    }
    j.floor("socketCut", 5);
    check(&mut j, "lifecycle", "EVENTS", vec![], lifecycle::events_value());
    check(&mut j, "lifecycle", "STALL_MS", vec![], JsValue::Number(lifecycle::STALL_MS));
    check(&mut j, "lifecycle", "LOOP_BLOCK_MS", vec![], JsValue::Number(lifecycle::LOOP_BLOCK_MS));
}
