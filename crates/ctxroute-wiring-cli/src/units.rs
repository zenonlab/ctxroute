//! Port of `service/render-units.js`: renders the listening sockets of an INSTALLED unit from
//! the configuration, behind the wiring generator's guards.
//! WARNING: the four guards are not optional: a timestamped backup whose path is PRINTED before
//! any write, an atomic write (temporary file then rename), a re-read that must come back
//! byte-identical, and the backup RESTORED on any mismatch. Removing one turns a failed install
//! into a unit nobody can recover by hand.

use ctxroute_jsvalue::JsStr;
use ctxroute_paths::runtime::{Host, http_listen_endpoints};

use crate::fsmsg;
use crate::units_pure::{Endpoint, render_launchd_plist, render_systemd_socket};

type Render = fn(&str, &[Endpoint]) -> Result<String, String>;

fn kind(flag: &str) -> Option<Render> {
    match flag {
        "--socket" => Some(render_systemd_socket),
        "--plist" => Some(render_launchd_plist),
        _ => None,
    }
}

pub fn run(h: &Host, args: &[String], stdout: &mut String) -> Result<(), String> {
    let target = args.get(1).filter(|t| !t.is_empty());
    let (Some(render), Some(target)) = (args.first().and_then(|k| kind(k)), target) else {
        return Err("usage: node service/render-units.js --socket <path> | --plist <path>".into());
    };
    if !h.is_absolute(&JsStr::from(target.as_str())) {
        return Err(format!(
            "the target must be an ABSOLUTE path; got {}. A relative one resolves against whatever directory the installer happened to be in.",
            ctxroute_jsvalue::quote(&ctxroute_jsvalue::JsValue::from(target.as_str()))
        ));
    }
    let before = fsmsg::read_text(target).map_err(|e| format!("cannot read {target}: {e}. Render the unit AFTER installing it, never before."))?;
    let endpoints: Vec<Endpoint> = http_listen_endpoints(h)
        .map_err(|e| format!("the configuration does not resolve: {e}"))?
        .into_iter()
        .map(|(host, port)| Endpoint { host: host.to_utf8_lossy(), port })
        .collect();
    let after = render(&before, &endpoints)?;
    if after == before {
        stdout.push_str(&format!("ctxroute: {target} already declares the {} socket(s) the configuration asks for \u{2014} nothing to change.\n", endpoints.len()));
        return Ok(());
    }
    let stamp: String = fsmsg::iso_now().chars().filter(|c| *c != ':' && *c != '.').collect();
    let backup = format!("{target}.ctxroute-backup-{stamp}");
    fsmsg::copy(target, &backup).map_err(|e| format!("cannot write the backup beside {target}: {e}. Refusing to modify a unit that could not be saved first."))?;
    stdout.push_str(&format!("backup: {backup}\n"));
    let temporary = format!("{target}.ctxroute-tmp");
    if let Err(e) = fsmsg::write(&temporary, &after).and_then(|()| fsmsg::rename(&temporary, target)) {
        let _ = std::fs::remove_file(&temporary);
        return Err(format!("cannot write {target}: {e}. The backup above is intact."));
    }
    if fsmsg::read_text(target)? != after {
        let _ = fsmsg::copy(&backup, target);
        return Err(format!("{target} did not come back byte-identical after writing. The backup was restored from {backup}."));
    }
    let listed: Vec<String> = endpoints.iter().map(|e| format!("{}:{}", e.host, ctxroute_jsvalue::number_to_string(e.port))).collect();
    stdout.push_str(&format!("ctxroute: {target} now declares {} listening socket(s) \u{2014} {}\n", endpoints.len(), listed.join(", ")));
    Ok(())
}
