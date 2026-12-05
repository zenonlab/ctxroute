//! What the daemon reads in a request's URL (ports of `routeOf`, `frameFromUrl` and
//! `harnessArgvFromUrl` of `src/hooks/http-server.js`): the route is the part before `?`, and the
//! query is read as `URLSearchParams` reads it (`+` is a space, `%XX` decoded, first value wins).

use ctxroute_jsvalue::JsValue;

/// `routeOf(url)`.
pub fn route_of(url: &str) -> &str {
    url.split('?').next().unwrap_or("")
}

fn decode(raw: &str) -> String {
    let bytes = raw.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'+' => out.push(b' '),
            b'%' if i + 2 < bytes.len() => {
                let hex = std::str::from_utf8(&bytes[i + 1..i + 3]).ok().and_then(|h| u8::from_str_radix(h, 16).ok());
                match hex {
                    Some(b) => {
                        out.push(b);
                        i += 3;
                        continue;
                    }
                    None => out.push(b'%'),
                }
            }
            b => out.push(b),
        }
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// `URLSearchParams.get(name)` over the query of `url` (the text between the FIRST and the
/// SECOND `?`, as `split('?')[1]`).
pub fn query_param(url: &str, name: &str) -> Option<String> {
    let query = url.split('?').nth(1).unwrap_or("");
    query.split('&').filter(|p| !p.is_empty()).find_map(|pair| {
        let (k, v) = pair.split_once('=').unwrap_or((pair, ""));
        (decode(k) == name).then(|| decode(v))
    })
}

/// `frameFromUrl(url, parseFrameArgs)`: `(frame, nbFrames)`.
pub fn frame_from_url(url: &str) -> (f64, f64) {
    let mut argv = Vec::new();
    for (key, flag) in [("frame", "--frame"), ("frames", "--frames")] {
        if let Some(v) = query_param(url, key) {
            argv.push(JsValue::from(flag));
            argv.push(JsValue::from(v.as_str()));
        }
    }
    ctxroute_lib::parse_frame_args(&JsValue::Array(argv))
}

/// `harnessArgvFromUrl(url)`.
pub fn harness_argv_from_url(url: &str) -> Vec<JsValue> {
    query_param(url, "harness").map_or_else(Vec::new, |h| vec![JsValue::from("--harness"), JsValue::from(h.as_str())])
}
