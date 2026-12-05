//! `ctxroute doctor` and `ctxroute deploy` (ports of `tools/doctor.js`, `tools/deploy.js` and
//! `src/deployed-scan.js`): the I/O half of the dead-man switch. Its decisions live in
//! `ctxroute-doctor-model` (differential against Node); here the disk, the processes, the
//! interfaces and the scheduler are MEASURED, and the verdicts printed.
//! WARNING: a hook must be silent; a DIAGNOSTIC must scream (exit != 0 + stderr). Opposite roles,
//! never merged: this crate never fails open. "I could not measure" is never "it is healthy".
#![forbid(unsafe_code)]

pub mod cli;
mod codex;
mod codex_text;
pub mod deploy;
mod deployed;
mod harness;
mod out;
mod probe;
mod probe_more;
pub mod scan;
mod waiter;
mod wiring;

pub use cli::cli;

use ctxroute_doctor_model::deploy::deployed_argument;
use ctxroute_doctor_model::notice::reduced_notice;
use ctxroute_jsvalue::{JsValue, object};
use ctxroute_paths::runtime::Host;

use out::Out;

/// The flags whose absence the reduced-run notice names (Node's own list, in its order).
const OPTIONAL_FLAGS: [&str; 4] = ["--settings", "--codex-hooks", "--codex-config", "--deployed"];

/// `process.argv[process.argv.indexOf(flag) + 1]` when the flag is there and its value truthy.
fn flag_value<'a>(args: &'a [String], flag: &str) -> Option<&'a str> {
    let i = args.iter().position(|a| a == flag)?;
    args.get(i + 1).map(String::as_str).filter(|v| !v.is_empty())
}

/// A child process with no console window (Node's `windowsHide: true`).
pub(crate) fn quiet_command(file: &str) -> std::process::Command {
    #[allow(unused_mut)]
    let mut c = std::process::Command::new(file);
    #[cfg(windows)]
    std::os::windows::process::CommandExt::creation_flags(&mut c, 0x0800_0000);
    c
}

/// A unique-enough suffix for a throwaway directory name.
pub(crate) fn stamp() -> u128 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos())
}

/// libuv's code for a spawn failure (`spawnSync git ENOENT`): a missing program, and on Windows a
/// missing working directory (ERROR_PATH_NOT_FOUND 3, ERROR_DIRECTORY 267, measured: Node says
/// ENOENT where Rust says os error 267).
pub(crate) fn errno_text(e: &std::io::Error) -> String {
    let missing = e.kind() == std::io::ErrorKind::NotFound || (cfg!(windows) && matches!(e.raw_os_error(), Some(2 | 3 | 267)));
    if missing { "ENOENT".into() } else { e.to_string() }
}

/// `process.env.CTXROUTE_REPO_DIR || path.join(__dirname, '..')`: the repository a deployed copy
/// is compared with (the install root standing for `__dirname/..`, decision D53).
pub(crate) fn repo_dir(h: &Host) -> String {
    h.var("CTXROUTE_REPO_DIR").unwrap_or_else(|| h.root.clone()).to_utf8_lossy()
}

/// `doctor [flags]`: the exit code (0 alive, 1 broken, 2 the tool itself failed).
pub fn run(h: &Host, args: &[String]) -> i32 {
    let mut out = Out::new(args.iter().any(|a| a == "--quiet"));
    let harness = if args.iter().any(|a| a == "--harness") { flag_value(args, "--harness") } else { flag_value(args, "--harnais") };
    if let Some(file) = harness {
        return harness::run(&out, file);
    }
    match doctor(h, &mut out, args) {
        Ok(code) => code,
        Err(e) => {
            out.err(&format!("\n\u{1F6A8} TOOL FAILURE \u{2014} the doctor itself crashed: {e}"));
            2
        }
    }
}

fn doctor(h: &Host, out: &mut Out, args: &[String]) -> Result<i32, String> {
    out.say("ctxroute doctor\n");
    probe::probe(out)?;
    if let Some(settings) = flag_value(args, "--settings") {
        wiring::check_install(h, out)?;
        wiring::check_wiring(h, out, settings)?;
    }
    if let Some(hooks) = flag_value(args, "--codex-hooks") {
        codex::check_codex_wiring(h, out, hooks);
    }
    if let Some(config) = flag_value(args, "--codex-config") {
        codex::check_codex_features(h, out, config);
    }
    let argv = JsValue::Array(args.iter().map(|a| JsValue::from(a.as_str())).collect());
    match deployed_argument(&argv, &|p| h.is_absolute(p)) {
        Ok(Some(dir)) => deployed::check_deployed(h, out, &dir.to_utf8_lossy()),
        Ok(None) => {}
        Err(e) => out.check("the --deployed argument is well-formed", false, &e),
    }
    notice(h, out, args);
    let failed = out.checks.iter().filter(|ok| !**ok).count();
    if failed > 0 || !out.quiet {
        out.log(&format!("\n{} ok, {failed} problem(s)", out.checks.len() - failed));
    }
    if failed > 0 {
        out.err("\n\u{1F6A8} ctxroute is BROKEN \u{2014} one or more paths of the framework are dead:");
        for p in &out.problems {
            out.err(&format!("   \u{2022} {p}"));
        }
        return Ok(1);
    }
    out.say("\u{2705} framework alive: the hook runs AND really injects.");
    Ok(0)
}

/// A REDUCED measurement must declare itself reduced: the groups not measured, and the
/// conventional settings.json when it exists but was not read (success channel: `--quiet` stays
/// silent).
fn notice(h: &Host, out: &Out, args: &[String]) {
    let dir = ctxroute_paths::runtime::fleet_hooks_dir(h);
    let settings = h.join(&[&dir, &"..".into(), &"settings.json".into()]);
    let exists = std::path::Path::new(&settings.to_utf8_lossy()).exists();
    let given: Vec<JsValue> = OPTIONAL_FLAGS.iter().filter(|f| flag_value(args, f).is_some()).map(|f| JsValue::from(*f)).collect();
    let lines = reduced_notice(&object(vec![
        ("flagsGiven", JsValue::Array(given)),
        ("ranCount", JsValue::Number(out.checks.len() as f64)),
        ("settingsPath", JsValue::String(settings)),
        ("settingsExists", JsValue::Bool(exists)),
    ]));
    if !lines.is_empty() {
        out.say("");
    }
    for line in lines {
        out.say(&line);
    }
}

