//! The wrapUp decision equals Node's `src/wrap-up-pure.js` over grids of valid and invalid
//! inputs: settings, observation and due, sensor silence, touched files (the `MAX_TOUCHED` edge
//! included), judges in perimeter, judge input, verdicts, decide, the refusal text and its
//! cut, report eviction, and every constant. Each function has a floor of DISTINCT answers.

use ctxroute_jsvalue::JsValue;
use ctxroute_oracle::{same, testkit::Judge};
use ctxroute_wrapup::{observe, settings, touched, verdict};
use ctxroute_jsvalue::{quote};
use ctxroute_oracle::testkit::case;

fn s(t: &str) -> JsValue {
    JsValue::from(t)
}

/// This suite's call shape over the shared differential harness.
struct Calls(Judge);

impl Calls {
    fn check(&mut self, name: &str, args: Vec<JsValue>, mine: JsValue) {
        let mut call = vec![s(name)];
        call.extend(args);
        self.0.check("wrapup.fn", name, call, Ok(mine));
    }

    fn floor(&self, name: &str, min: usize) {
        self.0.floor(name, min);
    }
}

fn judge() -> Calls {
    Calls(Judge::spawn())
}
const SETTINGS: [&str; 24] = [
    "~", "null", "5", "[]", "{}", "{\"enabled\":true}", "{\"enabled\":\"yes\"}", "{\"atPercent\":0}", "{\"atPercent\":99}",
    "{\"atPercent\":50.5}", "{\"maxNudges\":21}", "{\"judgeTimeoutSeconds\":540}", "{\"judgeTimeoutSeconds\":541}",
    "{\"message\":\"  \"}", "{\"message\":\"x {percent}\"}", "{\"messageFile\":\"\"}", "{\"message\":\"m\",\"messageFile\":\"f\"}",
    "{\"judges\":[]}", "{\"judges\":{\"a\":{\"command\":[\"node\",\"j.js\"]}}}", "{\"judges\":{\"a\":{\"command\":[]}}}",
    "{\"judges\":{\"a\":{\"command\":[\"\",\"x\"]}}}", "{\"judges\":{\"a\":5,\"b\":{\"command\":[\"x\"]}}}",
    "{\"enabled\":true,\"atPercent\":80,\"maxNudges\":2,\"judges\":{\"j\":{\"command\":[\"j\"]}}}", "{\"unknown\":1,\"enabled\":false}",
];

const OBSERVATIONS: [&str; 16] = [
    "~", "null", "5", "{}", "{\"window\":0,\"tokens\":5}", "{\"window\":200000,\"tokens\":150000}", "{\"window\":200000,\"percent\":71.9}",
    "{\"window\":200000,\"percent\":-1,\"tokens\":1000}", "{\"window\":\"200000\",\"tokens\":5}", "{\"window\":1000,\"tokens\":-5}",
    "{\"window\":1000,\"tokens\":-5,\"percent\":40}", "{\"window\":3,\"tokens\":2}", "{\"window\":200000}", "{\"window\":100,\"percent\":0}", "{\"window\":50,\"tokens\":10}", "{\"window\":1000,\"percent\":99.99,\"tokens\":3}",
];

#[test]
fn settings_and_observations_equal_node() {
    let mut j = judge();
    let consts = j.0.oracle.call("wrapup.constants", &[]).expect("constants");
    let mine = case(&format!(
        "{{\"SILENT_SENSOR_TURNS\":{},\"MAX_REPORTS\":{},\"MAX_TOUCHED\":{},\"JUDGE_CONTRACT_VERSION\":{},\"MAX_JUDGE_TIMEOUT_SECONDS\":{},\"DEFAULTS\":{{\"atPercent\":{},\"maxNudges\":{},\"judgeTimeoutSeconds\":{}}}}}",
        observe::SILENT_SENSOR_TURNS, verdict::MAX_REPORTS, touched::MAX_TOUCHED, settings::JUDGE_CONTRACT_VERSION, settings::MAX_JUDGE_TIMEOUT_SECONDS,
        settings::DEFAULT_AT_PERCENT, settings::DEFAULT_MAX_NUDGES, settings::DEFAULT_JUDGE_TIMEOUT_SECONDS
    ));
    assert!(same(&mine, &consts), "constants: rust={} node={}", quote(&mine), quote(&consts));
    j.check("defaultMessage", vec![], s(&settings::default_message()));
    let mut all = Vec::new();
    for raw in SETTINGS {
        let st = settings::settings_of(&case(raw));
        j.check("settingsOf", vec![case(raw)], st.clone());
        all.push(st);
    }
    j.floor("settingsOf", 16);
    for raw in OBSERVATIONS {
        j.check("observationOf", vec![case(raw)], observe::observation_of(&case(raw)));
        for state in ["~", "{\"a\":1,\"observation\":null}", "[1]"] {
            j.check("withObservation", vec![case(state), case(raw)], observe::with_observation(&case(state), &case(raw)));
        }
    }
    j.floor("observationOf", 8);
    let states = OBSERVATIONS.iter().map(|o| format!("{{\"observation\":{}}}", if *o == "~" { "null" } else { o })).chain(
        ["~", "{\"settled\":true,\"observation\":{\"window\":10,\"tokens\":9}}", "{\"sensorSilenceSaid\":true}", "{\"observation\":{\"window\":10,\"tokens\":8}}"].map(String::from),
    );
    for state in states.collect::<Vec<_>>() {
        for st in &all {
            j.check("isDue", vec![st.clone(), case(&state)], JsValue::Bool(observe::is_due(st, &case(&state))));
            for turns in ["2", "3", "\"3\"", "3.5", "~", "40"] {
                j.check("sensorSilent", vec![st.clone(), case(&state), case(turns)], JsValue::Bool(observe::sensor_silent(st, &case(&state), &case(turns))));
            }
        }
    }
    j.floor("isDue", 2);
    j.floor("sensorSilent", 2);
    for turns in ["3", "~", "\"x\""] {
        j.check("sensorSilenceNotice", vec![case(turns)], s(&observe::sensor_silence_notice(&case(turns))));
    }
}

fn many(count: usize, prefix: &str) -> String {
    let files: Vec<String> = (0..count).map(|i| format!("\"{prefix}{i}\"")).collect();
    format!("[{}]", files.join(","))
}

#[test]
fn touched_and_judges_equal_node() {
    let mut j = judge();
    let raws = ["~", "null", "{}", "{\"files\":5}", "{\"files\":[\"a\",\"\",3,\"b\"]}", "{\"files\":[],\"complete\":true}", "{\"files\":[\"a\"],\"complete\":\"true\"}", "{\"files\":[\"x\",\"y\"],\"complete\":true}"];
    for raw in raws {
        j.check("touchedOf", vec![case(raw)], touched::touched_of(&case(raw)));
    }
    j.floor("touchedOf", 5);
    let full = format!("{{\"x\":1,\"files\":{},\"complete\":true}}", many(999, "f"));
    let capped = format!("{{\"files\":{},\"complete\":false}}", many(1000, "f"));
    let states = [String::from("~"), "{\"x\":1}".into(), "{\"files\":[\"a\"],\"complete\":true,\"y\":2}".into(), "{\"files\":[\"a\"]}".into(), full, capped];
    for state in &states {
        for written in ["~", "[]", "[\"a\"]", "[\"b\",\"b\",\"\",7,\"c\"]", "[\"n1\",\"n2\",\"n3\"]"] {
            j.check("withTouched", vec![case(state), case(written)], touched::with_touched(&case(state), &case(written)));
        }
    }
    j.floor("withTouched", 8);
    let judges = case(
        "{\"a\":{\"command\":[\"ja\"],\"match\":[\"proj-a\"]},\"b\":{\"command\":[\"jb\"],\"match\":[\"proj-b\"]},\"c\":{\"command\":[\"jc\"],\"tool\":[\"Stop\"]},\"d\":{\"command\":[\"jd\"],\"match\":[\"nowhere\"]}}",
    );
    for cwd in ["\"/work/proj-a\"", "\"/elsewhere\"", "~"] {
        for t in ["{\"files\":[\"/x/proj-b/f.js\",\"/x/other.js\",\"/x/proj-a/g.js\"],\"complete\":true}", "{\"files\":[\"/x/proj-b/f.js\"]}", "null"] {
            for key in ["\"file_path\"", "\"\"", "~"] {
                for event in ["\"Stop\"", "\"SubagentStop\""] {
                    let args = vec![judges.clone(), case(cwd), case(event), case(t), case(key)];
                    let mine = touched::judges_for(&args[0], &args[1], &args[2], &args[3], &args[4]);
                    j.check("judgesFor", args, mine);
                }
            }
        }
    }
    j.floor("judgesFor", 8);
    for facts in [
        "{\"sessionId\":\"s\",\"cwd\":\"/p\",\"observation\":{\"window\":10,\"tokens\":8},\"atPercent\":70,\"nudges\":1,\"touched\":{\"files\":[\"a\"],\"complete\":true}}",
        "{}",
        "{\"observation\":5,\"touched\":null,\"extra\":1}",
        "{\"sessionId\":\"t\",\"nudges\":0,\"touched\":{\"files\":[]}}",
    ] {
        j.check("judgeInput", vec![case(facts)], touched::judge_input(&case(facts)));
    }
    j.floor("judgeInput", 3);
}

#[test]
fn verdicts_decisions_and_reports_equal_node() {
    let mut j = judge();
    let runs = [
        "{\"name\":\"a\",\"exitCode\":0}", "{\"name\":\"a\",\"exitCode\":0,\"spawnError\":\"ENOENT\"}", "{\"name\":\"a\",\"timedOut\":true,\"exitCode\":1}",
        "{\"name\":\"a\",\"exitCode\":1}", "{\"name\":\"a\",\"exitCode\":2,\"stdout\":\"  not done  \"}", "{\"name\":\"a\",\"exitCode\":2,\"stderr\":\" boom \"}",
        "{\"name\":\"a\",\"exitCode\":1,\"stdout\":\"{\\\"findings\\\":[{\\\"severity\\\":\\\"high\\\",\\\"file\\\":\\\"x.js\\\",\\\"message\\\":\\\"m\\\"},{\\\"message\\\":\\\"n\\\"},5,{}]}\"}",
        "{\"name\":\"a\",\"exitCode\":1,\"stdout\":\"{\\\"findings\\\":[]}\",\"stderr\":\"e\"}", "{\"name\":\"a\",\"exitCode\":1,\"stdout\":\"[1]\"}",
        "{\"name\":\"a\",\"exitCode\":null}", "{\"exitCode\":\"0\"}", "{\"name\":\"a\",\"exitCode\":3,\"stdout\":7}", "{\"name\":\"a\",\"spawnError\":\"\",\"exitCode\":-0}",
        "{\"name\":\"a\",\"exitCode\":1,\"stdout\":\"{\\\"findings\\\":{}}\"}",
    ];
    for run in runs {
        j.check("verdictOf", vec![case(run)], verdict::verdict_of(&case(run)));
    }
    j.floor("verdictOf", 11);
    let (pass, fail, broke) = ("{\"name\":\"p\",\"status\":\"pass\",\"text\":\"\"}", "{\"name\":\"f\",\"status\":\"fail\",\"text\":\"todo\"}", "{\"name\":\"b\",\"status\":\"broken\",\"text\":\"ENOENT\"}");
    let lists = [String::from("[]"), format!("[{pass}]"), format!("[{fail}]"), format!("[{broke}]"), format!("[{fail},{broke}]"), format!("[{pass},{broke},{fail},{fail}]")];
    for st in ["{\"maxNudges\":3}", "{\"maxNudges\":1}"] {
        for state in ["~", "{\"x\":1}", "{\"nudges\":0}", "{\"nudges\":1,\"x\":2}", "{\"nudges\":3}", "{\"nudges\":-1}", "{\"nudges\":2.5}", "{\"nudges\":\"2\"}", "[4]"] {
            for list in &lists {
                j.check("decide", vec![case(st), case(state), case(list)], verdict::decide(&case(st), &case(state), &case(list)));
            }
        }
    }
    j.floor("decide", 20);
    for message in ["\"Ctx {percent}% then {percent}\"", "\"no slot\"", "5"] {
        for (f, b) in [("[]", "[]"), (fail, broke)] {
            let (fl, bl) = (format!("[{}]", f.trim_matches(['[', ']'])), format!("[{}]", b.trim_matches(['[', ']'])));
            for budget in [10000.0, 120.0, 60.0, 0.0, 33.5] {
                let args = vec![case(message), case("72"), case(&fl), case(&bl), JsValue::Number(budget), s("/r/report.md")];
                let mine = verdict::reason_of(&args[0], &args[1], &args[2], &args[3], budget, &args[5]);
                j.check("reasonOf", args, mine);
            }
        }
    }
    j.floor("reasonOf", 12);
    let entries = "[{\"name\":\"b\",\"mtimeMs\":5},{\"name\":\"a\",\"mtimeMs\":5},{\"name\":\"\u{e9}\",\"mtimeMs\":9},{\"name\":\"E\",\"mtimeMs\":9},{\"name\":\"z\",\"mtimeMs\":1},{\"name\":\"y\",\"mtimeMs\":7}]";
    for list in [entries, "[]", "[{\"name\":\"only\",\"mtimeMs\":1}]"] {
        for max in [0usize, 1, 2, 4, 64] {
            let mine = JsValue::Array(verdict::reports_to_evict(&case(list), max).into_iter().map(JsValue::String).collect());
            j.check("reportsToEvict", vec![case(list), JsValue::Number(max as f64)], mine);
        }
    }
    j.floor("reportsToEvict", 6);
}
