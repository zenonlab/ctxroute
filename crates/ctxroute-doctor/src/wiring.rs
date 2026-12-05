//! `--settings <path>` (port of `checkInstall` + `checkWiring`, tools/doctor.js): the wiring lives
//! OUTSIDE the repo, so no test in the repo can see it; this shell only MEASURES (the file read
//! through its rename window, the declared bandwidth, the lane flag, the `src/hooks` consumers, the
//! disk, the interfaces, the scheduler) and prints. Every DECISION is in `ctxroute-doctor-model`
//! (`wiring_findings`, `declared_host_presence`) or `ctxroute-daemon-model` (the supervisor).
//! WARNING: never move a decision back here: this half is I/O, the decisions are differential.
//! The repository judged is `CTXROUTE_REPO_DIR`, else the install root (decision D53, as the
//! wiring generator), standing for Node's `__dirname/..`.

use ctxroute_doctor_model::deploy::declared_host_presence;
use ctxroute_doctor_model::findings::wiring_findings;
use ctxroute_jsops::{to_js_string, truthy};
use ctxroute_jsvalue::{JsStr, JsValue, object, parse};
use ctxroute_paths::runtime::Host;

use crate::out::Out;

fn text(v: &JsValue) -> String {
    to_js_string(v).to_utf8_lossy()
}

/// `paths.docsDir()`, its `.md` docs (never the `.md.example` templates) must not be empty.
pub fn check_install(h: &Host, out: &mut Out) -> Result<(), String> {
    out.say("\ninstallation:");
    let dir = ctxroute_paths::runtime::docs_dir(h)?.to_utf8_lossy();
    let docs = ctxroute_sys::dir::read_dir(&dir).map(|d| d.flatten().filter(|e| {
        let n = e.file_name().to_string_lossy().into_owned();
        n.ends_with(".md") && !n.ends_with(".md.example")
    }).count()).unwrap_or(0);
    out.check("at least one MCP server is documented (without a doc, the framework is useless)", docs > 0, &format!("No docs/mcp/*.md in {dir} \u{2014} the hook runs but has nothing to inject."));
    Ok(())
}

/// The bandwidth the user DECLARED (`frames`, `afterFrames`), `null` when absent or not an
/// integer >= 1: one reader for the Claude AND the Codex check.
pub fn declared_bandwidth(h: &Host) -> (JsValue, JsValue) {
    let cfg = ctxroute_adapters::load_config(h);
    let pick = |k: &str| {
        let v = cfg.field(k);
        if ctxroute_jsops::is_integer(v) && v.as_f64().is_some_and(|n| n >= 1.0) { v.clone() } else { JsValue::Null }
    };
    (pick("frames"), pick("afterFrames"))
}

/// The hooks whose source calls `clientLane(`, in Node's listing order (`ctxroute_sys::dir`).
fn consumers(hooks_dir: &str) -> Vec<JsValue> {
    let files: Vec<String> = ctxroute_sys::dir::read_dir(hooks_dir).map(|d| d.flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect()).unwrap_or_default();
    files
        .into_iter()
        .filter(|f| f.ends_with(".js"))
        .filter(|f| std::fs::read(std::path::Path::new(hooks_dir).join(f)).is_ok_and(|b| ctxroute_wiring_cli::generate::calls_client_lane(&String::from_utf8_lossy(&b))))
        .map(|f| JsValue::from(f.as_str()))
        .collect()
}

pub fn check_wiring(h: &Host, out: &mut Out, settings_path: &str) -> Result<(), String> {
    out.say(&format!("\nwiring ({settings_path}):"));
    let raw = match crate::waiter::read_through(h, out, settings_path) {
        Ok(raw) => raw,
        Err(detail) => {
            out.check("settings.json readable", false, &detail);
            return Ok(());
        }
    };
    let settings = parse(&JsStr::from(raw.as_str())).ok();
    out.check("settings.json is valid JSON", settings.as_ref().is_some_and(|s| !matches!(s, JsValue::Null)), &format!("invalid JSON: {settings_path}"));
    let Some(settings) = settings.filter(truthy) else { return Ok(()) };
    let (frames, after) = declared_bandwidth(h);
    let repo = JsStr::from(ctxroute_wiring_cli::generate::repo_root(h).as_str());
    let hooks_dir = h.join(&[&repo, &"src".into(), &"hooks".into()]);
    let input = object(vec![
        ("settings", settings),
        ("wantedFrames", frames),
        ("wantedAfterFrames", after),
        ("laneFlag", JsValue::from(ctxroute_hooks::client::LANE_FLAG)),
        ("consumers", JsValue::Array(consumers(&hooks_dir.to_utf8_lossy()))),
        ("repoDir", JsValue::String(h.join(&[&repo, &"tools".into()]))),
    ]);
    let findings = wiring_findings(&input).map_err(|e| format!("RangeError: {e}"))?;
    for f in findings.items() {
        if text(f.field("kind")) == "check" {
            out.check(&text(f.field("name")), truthy(f.field("ok")), &text(f.field("detail")));
            continue;
        }
        let file = to_js_string(f.field("file"));
        out.check(&text(f.field("existsName")), std::path::Path::new(&file.to_utf8_lossy()).exists(), &text(f.field("absentDetail")));
        let ours = h.join(&[&hooks_dir, &to_js_string(f.field("base"))]);
        out.check(&text(f.field("copyName")), h.resolve(&[&file]) == h.resolve(&[&ours]), &text(f.field("copyDetail")));
    }
    host_presence(h, out);
    supervisor(h, out);
    Ok(())
}

/// The declared listening address must still exist on this machine (tri-state: a name or an
/// unreadable interface list is `unmeasured`, said with its reason, never "healthy").
fn host_presence(h: &Host, out: &mut Out) {
    let host = ctxroute_paths::runtime::http_endpoint(h).map_or(JsValue::Null, |e| JsValue::String(e.host));
    let local: Vec<JsValue> = ctxroute_sys::ifaddr::local_addresses().unwrap_or_default().into_iter().map(|(_, a)| JsValue::from(a.as_str())).collect();
    let p = declared_host_presence(&object(vec![("host", host), ("localAddresses", JsValue::Array(local))]));
    if text(p.field("state")) == "unmeasured" {
        out.say(&format!("  \u{2139} the declared listening address was NOT judged: {}.", text(p.field("reason"))));
        return;
    }
    let available: Vec<String> = p.field("available").items().iter().map(text).collect();
    out.check(
        "the declared listening address exists on this machine",
        text(p.field("state")) == "present",
        &format!(
            "the wiring POSTs to {} and the daemon BINDS it, but NO interface on this machine carries that address \u{2014} the daemon cannot listen and every frame of every action is lost, in silence. Present here: {}. Reinstall the dedicated adapter (service/install-windows.ps1), or declare an address that exists in `http.host`.",
            text(p.field("host")),
            available.join(", ")
        ),
    );
}

/// Can the OS supervisor start the daemon at all? The scheduler is ASKED (read-only `/query`),
/// bounded at 10 s as Node bounds it; `unmeasured` is said, never counted as healthy.
fn supervisor(h: &Host, out: &mut Out) {
    let platform = h.platform.to_utf8_lossy();
    let lc = ctxroute_daemon_model::lifecycle::supervisor_query(&platform);
    let xml = lc.and_then(|(file, args)| {
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let got = crate::quiet_command(file).args(&args).output().ok().filter(|o| o.status.code() == Some(0)).map(|o| String::from_utf8_lossy(&o.stdout).into_owned());
            let _ = tx.send(got);
        });
        rx.recv_timeout(std::time::Duration::from_millis(10_000)).ok().flatten()
    });
    let v = ctxroute_daemon_model::lifecycle::supervisor_verdict(&platform, xml.as_deref());
    if v.verdict == "unmeasured" {
        out.say(&format!("  \u{2139} whether the OS supervisor can start the daemon was NOT judged: {}.", v.reason));
    } else {
        out.check("the OS supervisor can start the daemon", v.verdict == "armed", &v.reason);
    }
}
