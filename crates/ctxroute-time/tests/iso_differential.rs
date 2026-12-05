//! `iso_from_ms` against Node's `Date.prototype.toISOString` over every boundary that moves a
//! digit (epoch, leap days, century and 400-year rules, the four-digit year edges, the time value
//! bound) plus a dense sweep.

use ctxroute_jsvalue::JsValue;
use ctxroute_oracle::testkit::Judge;
use ctxroute_time::{MAX_TIME_MS, iso_from_ms};

fn rust(ms: i64) -> Result<JsValue, String> {
    iso_from_ms(ms).map(|s| JsValue::from(s.as_str())).ok_or_else(|| "Invalid time value".to_string())
}

#[test]
fn iso_equals_node() {
    let mut j = Judge::spawn();
    let day = 86_400_000i64;
    let mut domain: Vec<i64> = vec![0, -1, 1, 999, 1000, -1000, -1001, day - 1, day, -day, -day - 1, MAX_TIME_MS, -MAX_TIME_MS, MAX_TIME_MS + 1, -MAX_TIME_MS - 1];
    // Year edges: 0000, 9999/10000, -0001, and the 400/100/4-year leap rules.
    for iso_day in [-719_528i64, -719_529, 2_932_896, 2_932_897, 951_854, 951_855, 11_016, 11_017, -25_508, -25_509, 10_957, 10_956, 19_782, 19_783] {
        for off in [0, 1, day - 1] {
            domain.push(iso_day * day + off);
        }
    }
    let mut x: i64 = 0x2545_f491_4f6c_dd1d;
    for _ in 0..600 {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        domain.push(x.rem_euclid(2 * MAX_TIME_MS + 3) - MAX_TIME_MS - 1);
    }
    for ms in &domain {
        j.check("date.iso", "iso", vec![JsValue::Number(*ms as f64)], rust(*ms));
    }
    j.floor("iso", 600);
}
