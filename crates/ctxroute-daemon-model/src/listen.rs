//! Two listening-socket diagnoses (ports of `src/backlog-ceiling-pure.js` and
//! `src/http2-preface-pure.js`): SAY what the kernel allows for the accept queue (never refuse to
//! start), and recognise an HTTP/2 client knocking on this HTTP/1 port (RFC 9113 section 3.4,
//! the 24 octets, never a runtime error name). A prefix of the preface is a YES (TCP may hand over
//! fewer octets first); an empty opening is a NO.

use ctxroute_jsvalue::JsValue;

/// `{ backlog, backlogCap, backlogCapped }`: the asked queue, the kernel's ceiling, whether it cuts.
pub fn backlog_fields(declared: &JsValue, kernel_ceiling: &JsValue) -> (Option<f64>, Option<f64>, bool) {
    let finite = |v: &JsValue| match v {
        JsValue::Number(n) if n.is_finite() => Some(*n),
        _ => None,
    };
    let asked = finite(declared).filter(|n| *n > 0.0);
    let cap = finite(kernel_ceiling).filter(|n| *n >= 0.0);
    let capped = matches!((asked, cap), (Some(a), Some(c)) if c < a);
    (asked, cap, capped)
}

pub const HTTP2_CLIENT_PREFACE: &[u8] = b"PRI * HTTP/2.0\r\n\r\nSM\r\n\r\n";

pub fn looks_like_http2(opening: &[u8]) -> bool {
    let n = opening.len().min(HTTP2_CLIENT_PREFACE.len());
    n > 0 && opening[..n] == HTTP2_CLIENT_PREFACE[..n]
}

pub fn mismatch_notice(opening: &[u8], declared: &str) -> Option<String> {
    looks_like_http2(opening).then(|| {
        format!(
            "ctxroute: a client opened this connection with the HTTP/2 preface (RFC 9113) while this daemon serves {declared}. A cleartext port speaks one protocol or the other \u{2014} without TLS there is no ALPN, so nothing is negotiated and every request from this client will fail the same way. THIS BUILD SERVES HTTP/1 ONLY: there is no setting to change yet. Point that harness at the `command` lane, or open the HTTP/2 lane (it is one factory call \u{2014} the request handler is already compatible, measured)."
        )
    })
}
