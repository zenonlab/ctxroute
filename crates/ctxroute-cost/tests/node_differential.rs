//! Every function of `ctxroute-cost` equals `src/cost-pure.js`, through the oracle, on hand-picked
//! edge values and on 2,000 generated cases per function.

use ctxroute_cost::{Level, Reading, crossed, delivers, form_error, level_of, report, watched};
use ctxroute_jsvalue::{JsObject, JsStr, JsValue};
use ctxroute_oracle::Oracle;
use std::collections::HashMap;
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

fn level_value(l: &Level) -> JsValue {
    let mut o = JsObject::new();
    l.gesture.iter().for_each(|g| o.insert(JsStr::from("gesture"), JsValue::Number(*g)));
    l.session.iter().for_each(|s| o.insert(JsStr::from("session"), JsValue::Number(*s)));
    JsValue::Object(o)
}

#[test]
fn form_errors_equal_node() {
    let mut o = Oracle::spawn().expect("oracle");
    let mut values: Vec<JsValue> = [
        "null", "true", "false", "3", "\"x\"", "[]", "{}", "{\"gesture\":1}", "{\"session\":0}", "{\"gesture\":1.5}",
        "{\"gesture\":\"1\"}", "{\"x\":1}", "{\"gesture\":1,\"y\":2,\"z\":3}", "{\"gesture\":40000,\"session\":9}",
        "{\"gesture\":-1}", "{\"gesture\":1e21}", "{\"gesture\":null}", "{\"1\":2,\"gesture\":3}", "[1,2]",
    ]
    .iter()
    .map(|t| case(t))
    .collect();
    values.push(JsValue::Undefined);
    for n in [f64::NAN, f64::INFINITY, 1e300, 9007199254740993.0] {
        values.push(JsValue::Object({
            let mut m = JsObject::new();
            m.insert(JsStr::from("gesture"), JsValue::Number(n));
            m
        }));
    }
    for v in &values {
        let node = o.call("cost.formError", &[v.clone(), JsValue::from("cost")]).expect("call");
        assert_eq!(opt_string(form_error(v, "cost")), node, "formError({v:?})");
    }
}

#[test]
fn report_and_friends_equal_node_on_generated_cases() {
    let mut o = Oracle::spawn().expect("oracle");
    let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
    for case in 0..2000 {
        let n = rng.next(8) as usize;
        let docs: Vec<JsStr> = (0..n).map(|i| JsStr::from(format!("d{}{i}", rng.next(3)))).collect();
        let mut sizes = HashMap::new();
        let mut levels = HashMap::new();
        let (mut size_map, mut level_map, mut labels) = (JsObject::new(), JsObject::new(), JsObject::new());
        for d in &docs {
            let s = rng.next(1000) as f64;
            let l = match rng.next(4) {
                0 => None,
                1 => Some(Level { gesture: Some(1.0 + rng.next(1500) as f64), session: None, share: None }),
                2 => Some(Level { gesture: None, session: Some(1.0 + rng.next(3000) as f64), share: None }),
                _ => Some(Level { gesture: Some(1.0 + rng.next(1500) as f64), session: Some(1.0 + rng.next(3000) as f64), share: None }),
            };
            sizes.insert(d.clone(), s);
            levels.insert(d.clone(), l);
            size_map.insert(d.clone(), JsValue::Number(s));
            level_map.insert(d.clone(), l.as_ref().map_or(JsValue::Null, level_value));
            labels.insert(d.clone(), JsValue::from(format!("docs/{}.md", d.to_utf8_lossy()).as_str()));
        }
        let session = rng.next(4000) as f64;
        let size = |d: &JsStr| sizes[d];
        let label = |d: &JsStr| labels.get(d).and_then(JsValue::as_str).map(JsStr::to_utf8_lossy);
        let told: Vec<JsStr> = docs.iter().filter(|_| rng.next(2) == 0).cloned().collect();
        assert_eq!(JsValue::Bool(delivers(&docs, &told)), o.call("cost.delivers", &[JsValue::texts(&docs), JsValue::texts(&told)]).expect("delivers"));
        let reading = Reading { gesture: rng.next(5000) as f64, session: session + rng.next(9000) as f64, share: None };
        let mut r = JsObject::new();
        r.insert(JsStr::from("gesture"), JsValue::Number(reading.gesture));
        r.insert(JsStr::from("session"), JsValue::Number(reading.session));
        let args = [JsValue::Object(r.clone()), JsValue::texts(&docs), JsValue::Object(size_map), JsValue::Object(labels.clone())];
        assert_eq!(JsValue::from(report(&reading, &docs, size, label).as_str()), o.call("cost.report", &args).expect("report"), "report case {case}");
        if let Some(Some(l)) = docs.first().map(|d| levels[d]) {
            let node = o.call("cost.crossed", &[level_value(&l), JsValue::Object(r)]).expect("crossed");
            assert_eq!(JsValue::Bool(crossed(&l, &reading)), node, "crossed case {case}");
            assert_eq!(level_of(&level_value(&l)), l);
        }
    }
}

#[test]
fn watched_equals_node() {
    let mut o = Oracle::spawn().expect("oracle");
    let configs = ["{}", "{\"cost\":{}}", "{\"defaults\":{\"file\":{\"cost\":false}}}", "{\"defaults\":{\"file\":{}}}", "{\"defaults\":[{\"cost\":1}]}", "{\"defaults\":\"x\"}", "null", "3"];
    let decls = ["[]", "[{}]", "[{\"cost\":{\"gesture\":1}}]", "[null, 3]"];
    for c in configs {
        for d in decls {
            let (cv, dv) = (case(c), case(d));
            let node = o.call("cost.watched", &[cv.clone(), dv.clone()]).expect("watched");
            assert_eq!(JsValue::Bool(watched(&cv, dv.items())), node, "watched({c}, {d})");
        }
    }
}
