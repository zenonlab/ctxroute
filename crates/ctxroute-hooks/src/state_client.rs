//! The client of the ONE process that owns the state (port of `src/hooks/state-client.js`): a
//! frame POSTs its payload to the daemon's rendezvous and receives the finished answer.
//! WARNING: no daemon is an IMMEDIATE kernel fact (ENOENT on a missing pipe, ECONNREFUSED on a
//! dead socket), never a timeout; there is no timer here and none may be added.
//! WARNING: the answer's status is not read (as Node): the daemon's body is the answer, an empty
//! or non-JSON body is `None` with NO error, a failure of the exchange is `None` WITH the
//! kernel's error, which the turn counter turns into its one notice per session.

use ctxroute_jsops::{to_js_string, truthy};
use ctxroute_jsvalue::{JsStr, JsValue, quote};
use ctxroute_paths::runtime::Host;

/// What one exchange produced: the parsed answer, or the error that ended it.
#[derive(Debug)]
pub struct Reply {
    pub response: Option<JsValue>,
    pub error: Option<std::io::Error>,
}

/// `request(route, payload, { socketPath }, done)`. `Err` = the rendezvous could not be named
/// (Node's `endpoint()` throws synchronously, before any I/O).
pub fn request(h: &Host, route: &str, payload: &JsValue, socket_path: Option<&str>) -> Result<Reply, String> {
    let address = match socket_path.filter(|s| !s.is_empty()) {
        Some(s) => s.to_string(),
        None => ctxroute_endpoint::endpoint(h, &ctxroute_endpoint::Options::default())?,
    };
    let body = quote(payload);
    let exchange = ctxroute_http::transport::connect(&ctxroute_endpoint::kernel_address(&address)).and_then(|mut s| ctxroute_http::client::post(s.as_mut(), route, body.as_bytes()));
    Ok(match exchange {
        Err(error) => Reply { response: None, error: Some(error) },
        Ok(answer) => {
            let text = String::from_utf8_lossy(&answer.body);
            let response = if text.is_empty() { None } else { ctxroute_jsvalue::parse(&JsStr::from(text.as_ref())).ok() };
            Reply { response, error: None }
        }
    })
}

/// `ask(payload, { frame, frames, socketPath }, done)`: the gate route with the frame
/// coordinates, `|| 1` on each (a falsy coordinate is frame 1 of 1).
pub fn ask(h: &Host, payload: &JsValue, frame: &JsValue, frames: &JsValue, socket_path: Option<&str>) -> Result<Reply, String> {
    let coordinate = |v: &JsValue| if truthy(v) { to_js_string(v).to_utf8_lossy() } else { "1".to_string() };
    let route = format!("{}?frame={}&frames={}", ctxroute_profile::ROUTES.gate, coordinate(frame), coordinate(frames));
    request(h, &route, payload, socket_path)
}
