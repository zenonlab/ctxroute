//! The pressure words of `ctxroute-cost` (`share`, `gap`, `tiers`, 2026-12-03) equal
//! `src/cost-pure.js`, through the oracle: hand-picked edge values for every form, and generated
//! cases for the readings. Seen red by sabotage (a strict `>` in `active_tier`, an unknown window
//! that withholds in `gap_met`).

use ctxroute_cost::{Level, Reading, active_tier, crossed, form_error, gap_form_error, gap_met, level_of, percent, report, share_of, watched};
use ctxroute_jsvalue::{JsObject, JsStr, JsValue};
use ctxroute_oracle::Oracle;
use ctxroute_oracle::testkit::case;

struct Rng(u64);
impl Rng {
    fn next(&mut self, n: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % n
    }
}

fn opt_string(v: Option<String>) -> JsValue {
    v.map_or(JsValue::Null, |s| JsValue::from(s.as_str()))
}

fn opt_number(v: Option<f64>) -> JsValue {
    JsValue::from(v)
}

const SHARES: [&str; 22] = [
    "null", "1", "\"\"", "\"%\"", "\"0%\"", "\"0.0%\"", "\"1%\"", "\"30%\"", "\"30.5%\"", "\"100%\"", "\"100.0%\"", "\"100.01%\"",
    "\"101%\"", "\"007%\"", "\"1.%\"", "\".5%\"", "\"-5%\"", "\"5 %\"", "\"5%%\"", "\"5\"", "\"1e2%\"", "\"50%x\"",
];

#[test]
fn percent_and_share_forms_equal_node() {
    let mut o = Oracle::spawn().expect("oracle");
    for t in SHARES {
        let v = case(t);
        assert_eq!(opt_number(percent(Some(&v))), o.call("cost.percent", &[v.clone()]).expect("percent"), "percent({t})");
    }
    assert_eq!(opt_number(percent(None)), o.call("cost.percent", &[JsValue::Undefined]).expect("percent"));
    for (chars, window) in [(0.0, None), (10.0, Some(0.0)), (10.0, Some(-1.0)), (50.0, Some(200.0)), (7.0, Some(3.0))] {
        let w = opt_number(window);
        assert_eq!(opt_number(share_of(chars, window)), o.call("cost.shareOf", &[JsValue::Number(chars), w]).expect("shareOf"));
    }
    let mut values: Vec<&str> = vec![
        "{\"share\":\"30%\"}", "{\"share\":\"0%\"}", "{\"share\":30}", "{\"share\":null}", "{\"gesture\":5,\"share\":\"x\"}",
        "{\"gesture\":1.5,\"share\":\"30%\"}", "{\"session\":9,\"share\":\"100%\"}", "{\"share\":\"30%\",\"y\":1}", "{}", "[]",
    ];
    values.extend(["null", "\"30%\""]);
    for t in values {
        let v = case(t);
        assert_eq!(opt_string(form_error(&v, "cost")), o.call("cost.formError", &[v.clone(), JsValue::from("cost")]).expect("call"), "formError({t})");
    }
}

#[test]
fn gap_forms_equal_node() {
    let mut o = Oracle::spawn().expect("oracle");
    for t in [
        "null", "3", "\"x\"", "[]", "[1]", "{}", "{\"chars\":1}", "{\"chars\":0}", "{\"chars\":1.5}", "{\"chars\":\"5\"}", "{\"chars\":-3}",
        "{\"share\":\"10%\"}", "{\"share\":\"0%\"}", "{\"share\":10}", "{\"chars\":100,\"share\":\"5%\"}", "{\"chars\":100,\"z\":1}",
        "{\"x\":1,\"y\":2}", "{\"chars\":1e21}", "{\"chars\":null}", "{\"share\":null}",
    ] {
        let v = case(t);
        assert_eq!(opt_string(gap_form_error(&v)), o.call("cost.gapFormError", &[v.clone()]).expect("call"), "gapFormError({t})");
    }
}

#[test]
fn gap_met_active_tier_crossed_and_report_equal_node_on_generated_cases() {
    let mut o = Oracle::spawn().expect("oracle");
    let mut rng = Rng(0x2545_F491_4F6C_DD1D);
    let gaps = ["{\"chars\":100}", "{\"share\":\"10%\"}", "{\"chars\":50,\"share\":\"5%\"}", "{\"share\":\"100%\"}"].map(case);
    let tier_lists = [
        "[{\"share\":\"20%\",\"mode\":\"once\"}]",
        "[{\"share\":\"60%\",\"enforce\":\"lock\"},{\"share\":\"20%\",\"mode\":\"dumb\"}]",
        "[{\"share\":\"20%\"},{\"share\":\"20.5%\"},{\"share\":\"bad\"}]",
        "[]",
    ]
    .map(case);
    let (mut held, mut reached) = (0, 0);
    for n in 0..2000 {
        let window = match rng.next(4) {
            0 => None,
            1 => Some(0.0),
            _ => Some(100.0 + rng.next(2000) as f64),
        };
        let since = rng.next(400) as f64;
        let gap = &gaps[rng.next(gaps.len() as u64) as usize];
        let mine = gap_met(gap, since, window);
        if !mine {
            held += 1;
        }
        let node = o.call("cost.gapMet", &[gap.clone(), JsValue::Number(since), opt_number(window)]).expect("gapMet");
        assert_eq!(JsValue::Bool(mine), node, "gapMet case {n}: {gap:?} since={since} window={window:?}");

        // The exact tier boundaries are drawn on purpose: `>=` against `>` differs ONLY there.
        let share = match rng.next(5) {
            0 => None,
            1 => Some([20.0, 20.5, 60.0][rng.next(3) as usize]),
            _ => Some(rng.next(1000) as f64 / 10.0),
        };
        let tiers = &tier_lists[rng.next(tier_lists.len() as u64) as usize];
        let mine = active_tier(tiers.as_array().expect("list"), share).cloned();
        if mine.is_some() {
            reached += 1;
        }
        let node = o.call("cost.activeTier", &[tiers.clone(), opt_number(share)]).expect("activeTier");
        assert_eq!(mine.unwrap_or(JsValue::Null), node, "activeTier case {n}: {tiers:?} share={share:?}");

        let level_text = ["{\"share\":\"30%\"}", "{\"gesture\":500,\"share\":\"75.5%\"}", "{\"session\":900}"][rng.next(3) as usize];
        let level: Level = level_of(&case(level_text));
        let reading = Reading { gesture: rng.next(800) as f64, session: rng.next(3000) as f64, share };
        let mut r = JsObject::new();
        r.insert(JsStr::from("gesture"), JsValue::Number(reading.gesture));
        r.insert(JsStr::from("session"), JsValue::Number(reading.session));
        if rng.next(2) == 0 || share.is_some() {
            r.insert(JsStr::from("share"), opt_number(share));
        }
        let node = o.call("cost.crossed", &[case(level_text), JsValue::Object(r.clone())]).expect("crossed");
        assert_eq!(JsValue::Bool(crossed(&level, &reading)), node, "crossed case {n}");
        let docs = [JsStr::from("a")];
        let mut sizes = JsObject::new();
        sizes.insert(JsStr::from("a"), JsValue::Number(12.0));
        let mut labels = JsObject::new();
        labels.insert(JsStr::from("a"), JsValue::from("docs/a.md"));
        let args = [JsValue::Object(r), JsValue::Array(vec![JsValue::from("a")]), JsValue::Object(sizes), JsValue::Object(labels)];
        let mine = report(&reading, &docs, |_| 12.0, |_| Some("docs/a.md".into()));
        assert_eq!(JsValue::from(mine.as_str()), o.call("cost.report", &args).expect("report"), "report case {n}");
    }
    // Anti-vacuity: both outcomes of each judge occur.
    assert!(held > 100 && held < 1900, "gapMet held {held} of 2000");
    assert!(reached > 100 && reached < 1900, "activeTier reached {reached} of 2000");
}

#[test]
fn watched_reads_every_volume_word_where_node_does() {
    let mut o = Oracle::spawn().expect("oracle");
    let configs = [
        "{}", "{\"defaultGap\":{\"chars\":5}}", "{\"defaultTiers\":[]}", "{\"gap\":{\"chars\":5}}",
        "{\"skills\":{\"s\":{\"tiers\":[]}}}", "{\"skills\":{\"s\":{\"mode\":\"once\"}}}", "{\"defaults\":{\"file\":{\"gap\":{}}}}", "null",
    ];
    let decls = ["[]", "[{\"cost\":{}}]", "[{\"gap\":1}]", "[{\"tiers\":[]}]", "[{\"mode\":\"once\"}]", "[null]"];
    for c in configs {
        for d in decls {
            let (config, list) = (case(c), case(d));
            let mine = watched(&config, list.as_array().expect("list"));
            let node = o.call("cost.watched", &[config.clone(), list.clone()]).expect("watched");
            assert_eq!(JsValue::Bool(mine), node, "watched({c}, {d})");
        }
    }
}
