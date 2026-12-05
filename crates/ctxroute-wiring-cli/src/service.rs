//! The facts the service installers and proofs (`service/*`) used to ask `node` for, answered by
//! the shipped binary from the SAME resolution points the daemon itself uses:
//! - `service-facts host|port` = `paths.httpEndpoint()` (`ctxroute_paths::runtime::http_endpoint`),
//!   the single resolution point the daemon binds with and the wiring generator writes URLs from;
//! - `service-facts lifecycle` = `lifecycle-pure.resolveMode(paths.httpLifecycle().lifecycle)`,
//!   the very call the daemon makes before it starts (`ctxroute_daemon_model::lifecycle`);
//! - `check-json <file>` = `JSON.parse` of a daemon answer (the verify scripts' "200 alone is
//!   not the proof, the body must parse");
//! - `free-port` = a port the kernel just handed out on 127.0.0.1 and that nothing holds any more
//!   (`net.createServer().listen(0)` then close, in Node).
//! WARNING: each answer is the value alone, one line, exactly what `node -p` printed; a fact that
//! does not resolve is a NAMED REFUSAL (exit 2), never a default: an installer handed a guessed
//! port or mode registers a task nobody declared. NEVER re-decide a fact here: two resolutions of
//! one setting diverge in silence.

use ctxroute_jsvalue::{JsStr, number_to_string, parse, syntax_message};
use ctxroute_paths::runtime::{Host, http_endpoint, http_lifecycle};

const FACTS: [&str; 3] = ["host", "port", "lifecycle"];

pub fn facts(h: &Host, args: &[String], stdout: &mut String) -> Result<(), String> {
    let word = args.first().map_or("", String::as_str);
    let value = match word {
        "host" => http_endpoint(h)?.host.to_utf8_lossy(),
        "port" => number_to_string(http_endpoint(h)?.port),
        "lifecycle" => {
            let (declared, _) = http_lifecycle(h);
            let mode = ctxroute_daemon_model::lifecycle::resolve_mode(&declared, &h.platform.to_utf8_lossy(), &ctxroute_sys::net::os_version());
            if let Some(refusal) = mode.refusal {
                return Err(refusal);
            }
            mode.mode
        }
        _ => return Err(format!("usage: ctxroute wiring service-facts <{}>; got {word:?}", FACTS.join("|"))),
    };
    stdout.push_str(&value);
    stdout.push('\n');
    Ok(())
}

pub fn check_json(args: &[String], _stdout: &mut String) -> Result<(), String> {
    let Some(file) = args.first().filter(|f| !f.is_empty()) else {
        return Err("usage: ctxroute wiring check-json <file>".into());
    };
    let bytes = std::fs::read(file).map_err(|e| format!("cannot read {file}: {e}"))?;
    let text = JsStr::from(String::from_utf8_lossy(&bytes).as_ref());
    parse(&text).map(|_| ()).map_err(|_| format!("{file} is not JSON ({})", syntax_message(&text).unwrap_or_default()))
}

pub fn free_port(stdout: &mut String) -> Result<(), String> {
    // WARNING: bound then RELEASED before the port is printed: the control cell needs a port
    // where NOTHING listens, so the listener must be closed when the caller connects.
    let port = {
        let listener = std::net::TcpListener::bind(("127.0.0.1", 0)).map_err(|e| format!("the kernel handed out no port on 127.0.0.1 ({e})"))?;
        listener.local_addr().map_err(|e| format!("the bound port cannot be read back ({e})"))?.port()
    };
    stdout.push_str(&format!("{port}\n"));
    Ok(())
}
