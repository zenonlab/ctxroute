//! `Number.prototype.toString()` (radix 10), ECMAScript Number::toString. The shortest digits
//! that round-trip come from Rust's float formatting (shortest representation, closest on ties);
//! the layout below is the spec's: plain up to 21 integer digits, `0.000001` down to 1e-6,
//! exponent form `1e+21` / `1.5e-7` outside.

/// `String(x)` for a number.
pub fn number_to_string(x: f64) -> String {
    if x.is_nan() {
        return "NaN".into();
    }
    if x == 0.0 {
        return "0".into();
    }
    if x.is_infinite() {
        return if x > 0.0 { "Infinity".into() } else { "-Infinity".into() };
    }
    let sign = if x < 0.0 { "-" } else { "" };
    let (digits, n) = shortest_digits(x.abs());
    let k = digits.len() as i32;
    let body = if k <= n && n <= 21 {
        format!("{digits}{}", "0".repeat((n - k) as usize))
    } else if 0 < n && n <= 21 {
        format!("{}.{}", &digits[..n as usize], &digits[n as usize..])
    } else if -6 < n && n <= 0 {
        format!("0.{}{digits}", "0".repeat((-n) as usize))
    } else {
        let e = n - 1;
        let exp = if e >= 0 { format!("+{e}") } else { e.to_string() };
        match k {
            1 => format!("{digits}e{exp}"),
            _ => format!("{}.{}e{exp}", &digits[..1], &digits[1..]),
        }
    };
    format!("{sign}{body}")
}

/// The shortest decimal digits `s` and exponent `n` with x = 0.s * 10^n (spec's k digits, n).
/// WARNING: Rust's shortest formatting finds the shortest LENGTH k but, when two k-digit values
/// both round-trip, may pick the farther one (46 of 200,000 random doubles, measured against
/// Node). The spec demands the CLOSEST: the correctly rounded k-digit value is taken whenever it
/// round-trips, Rust's shortest digits otherwise.
fn shortest_digits(x: f64) -> (String, i32) {
    let (digits, n) = split_exp(&format!("{x:e}"));
    let k = digits.len();
    let (closest, n2) = split_exp(&format!("{x:.prec$e}", prec = k - 1));
    let round_trips = format!("0.{closest}e{n2}").parse::<f64>().is_ok_and(|y| y == x);
    if closest.len() == k && round_trips { (closest, n2) } else { (digits, n) }
}

fn split_exp(e: &str) -> (String, i32) {
    let (mantissa, exp) = e.split_once('e').unwrap_or((e, "0"));
    let digits: String = mantissa.chars().filter(char::is_ascii_digit).collect();
    let digits = digits.trim_end_matches('0');
    let digits = if digits.is_empty() { "0" } else { digits };
    (digits.to_string(), exp.parse::<i32>().unwrap_or(0) + 1)
}
