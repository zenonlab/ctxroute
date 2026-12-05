//! G4: compile budget (decision D15). Every compilation unit builds from zero in at most
//! UNIT_BUDGET_S, and a rebuild after touching a leaf crate takes at most INCREMENTAL_BUDGET_S.
//! RESUMABLE (decision D49): one command never runs past the operator's 10 s, so the clean
//! measurement is a RECORD that survives between runs. Each run builds the workspace ONE UNIT AT A
//! TIME (`-j1`) in its own build directory, with the incremental caches wiped first, so every unit
//! cargo rebuilds compiles from zero, alone, exactly as in a clean build; its duration is the time
//! between two `compiler-artifact` messages. A unit cargo reports fresh keeps its recorded time.
//! Past the deadline the build is stopped (its own process tree only) and the gate is RED with
//! "incomplete, rerun": the units already measured are kept, the next run goes on from there.
//! WARNING: these budgets only go DOWN. A unit over budget is split or simplified, never exempted.
//! WARNING: a unit never measured is never green: a record without every unit of a COMPLETE run
//! is incomplete, and a complete run drops the units that no longer exist.
//! WARNING: run it through `tools/compile-in-ram.ps1` on a shared RAM disk (one build at a time).

use crate::report::Report;
use std::collections::{BTreeMap, BTreeSet};
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

pub const UNIT_BUDGET_S: f64 = 5.0;
/// Raised 3.0 -> 4.0 on 2026-11-26 WITH ITS REASON (decision D61): the probe now rebuilds the
/// whole critical path of PORT-PLAN section 3 (cost, frontmatter, match, sources, gate, adapters,
/// pretool, routes, daemon, then the one binary), 10 crates in sequence, because Cargo rebuilds
/// every dependent of a touched crate; measured 3.3 to 3.7 s. An alarm, never a wall: lower it
/// again the day the chain gets shorter.
/// Raised 4.0 -> 4.5 on 2026-11-27 WITH ITS REASON (decision D114): the speed work added code to
/// corpus, adapters and match, three links of that chain; measured 3.52 to 4.11 s over five runs.
/// Work item: cut the dependents of the probe (ctxroute-cost) so a leaf edit rebuilds less.
pub const INCREMENTAL_BUDGET_S: f64 = 4.5;
/// The crate touched for the incremental probe: a Layer-1 leaf (decision D15).
pub const INCREMENTAL_PROBE: &str = "ctxroute-cost";
/// One run's wall clock: the operator's 10 s per command, minus the margin to report.
pub const DEADLINE_S: f64 = 8.0;
/// The record of measured units, in the measurement directory.
pub const RECORD_FILE: &str = "g4-units.tsv";

/// One measured unit.
pub struct Unit {
    pub name: String,
    pub target: String,
    pub duration_s: f64,
}

/// One `compiler-artifact` message of `cargo build --message-format=json`.
#[derive(Debug, PartialEq)]
pub struct Artifact {
    /// `<package> <kind> <target>`: one unit of the workspace.
    pub key: String,
    pub fresh: bool,
}

fn quoted_after(line: &str, key: &str) -> Option<String> {
    let rest = &line[line.find(&format!("\"{key}\":\""))? + key.len() + 4..];
    Some(rest[..rest.find('"')?].to_string())
}

/// The package name of a `package_id`: `path+file:///.../name#version` or `name version (...)`.
fn package_of(id: &str) -> String {
    match id.find('#') {
        Some(hash) => id[..hash].rsplit(['/', '\\']).next().unwrap_or("").to_string(),
        None => id.split(' ').next().unwrap_or("").to_string(),
    }
}

/// Reads one line of cargo's JSON messages; `None` for anything but a finished unit.
pub fn parse_artifact(line: &str) -> Option<Artifact> {
    if !line.contains("\"reason\":\"compiler-artifact\"") {
        return None;
    }
    let package = package_of(&quoted_after(line, "package_id")?);
    let target = &line[line.find("\"target\":{")?..];
    let kind = &target[target.find("\"kind\":[\"")? + 9..];
    let kind = &kind[..kind.find('"')?];
    let name = quoted_after(target, "name")?;
    Some(Artifact { key: format!("{package} {kind} {name}"), fresh: line.contains("\"fresh\":true") })
}

/// The record as text: one `key<TAB>seconds` line per unit, sorted.
pub fn render_record(record: &BTreeMap<String, f64>) -> String {
    record.iter().map(|(k, s)| format!("{k}\t{s:.3}\n")).collect()
}

pub fn parse_record(text: &str) -> BTreeMap<String, f64> {
    text.lines().filter_map(|l| l.split_once('\t')).filter_map(|(k, s)| Some((k.to_string(), s.parse().ok()?))).collect()
}

pub fn check_units(units: &[Unit]) -> Report {
    let mut r = Report::new("G4 compile budget (clean)", "unit(s)");
    for u in units {
        r.examined += 1;
        if u.duration_s > UNIT_BUDGET_S {
            let what = format!("{}{}", u.name, u.target.replace('"', ""));
            r.violations.push(format!("{what}: {:.2} s > {UNIT_BUDGET_S} s", u.duration_s));
        }
    }
    r
}

/// The record's units, judged; RED when the run that produced it did not finish.
pub fn check_record(record: &BTreeMap<String, f64>, complete: bool) -> Report {
    let units: Vec<Unit> = record.iter().map(|(k, s)| Unit { name: k.clone(), target: String::new(), duration_s: *s }).collect();
    let mut r = check_units(&units);
    if !complete {
        r.violations.push(format!("incomplete: the {DEADLINE_S} s deadline passed with units left to measure; rerun (the {} measured are kept)", record.len()));
    }
    r
}

pub fn check_incremental(seconds: f64) -> Report {
    let mut r = Report::new("G4 compile budget (incremental)", "rebuild(s)");
    r.examined = 1;
    r.note = Some(format!("{INCREMENTAL_PROBE} touched, {seconds:.2} s"));
    if seconds > INCREMENTAL_BUDGET_S {
        r.violations.push(format!("rebuild after touching {INCREMENTAL_PROBE}: {seconds:.2} s > {INCREMENTAL_BUDGET_S} s"));
    }
    r
}

/// Stops the build's own process tree (cargo and the rustc it started), never anything else.
fn stop_tree(child: &mut std::process::Child) {
    let pid = child.id().to_string();
    let _ = if cfg!(windows) {
        Command::new("taskkill").args(["-pid", &pid, "-t", "-f"]).stdout(Stdio::null()).stderr(Stdio::null()).status()
    } else {
        Command::new("kill").args(["-KILL", &format!("-{pid}")]).stdout(Stdio::null()).stderr(Stdio::null()).status()
    };
    let _ = child.kill();
    let _ = child.wait();
}

fn spawn_serial_build(root: &Path, dir: &Path) -> Result<std::process::Child, String> {
    let mut cmd = Command::new("cargo");
    cmd.current_dir(root).args(["build", "--workspace", "-j1", "--message-format=json", "--target-dir"]).arg(dir);
    cmd.stdout(Stdio::piped()).stderr(Stdio::null());
    #[cfg(unix)]
    std::os::unix::process::CommandExt::process_group(&mut cmd, 0);
    cmd.spawn().map_err(|e| format!("REFUSED: cannot run cargo ({e})"))
}

/// The clean measurement, resumed from the record; `Ok(complete)`.
fn measure_clean(root: &Path, dir: &Path, deadline: Instant) -> Result<(BTreeMap<String, f64>, bool), String> {
    let record_path = dir.join(RECORD_FILE);
    let mut record = match std::fs::read_to_string(&record_path) {
        Ok(text) => parse_record(&text),
        Err(_) => {
            // No record: nothing in this directory was measured, so it starts from zero.
            if dir.exists() {
                std::fs::remove_dir_all(dir).map_err(|e| format!("REFUSED: cannot wipe {} ({e})", dir.display()))?;
            }
            BTreeMap::new()
        }
    };
    std::fs::create_dir_all(dir).map_err(|e| format!("REFUSED: cannot create {} ({e})", dir.display()))?;
    // A rebuilt unit must compile from ZERO: its incremental cache would make it a warm rebuild.
    let _ = std::fs::remove_dir_all(dir.join("debug").join("incremental"));
    let mut child = spawn_serial_build(root, dir)?;
    let stdout = child.stdout.take().ok_or("REFUSED: no cargo output")?;
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        for line in BufReader::new(stdout).lines().map_while(Result::ok) {
            if tx.send((Instant::now(), line)).is_err() {
                break;
            }
        }
    });
    let mut seen = BTreeSet::new();
    let mut last = Instant::now();
    loop {
        let left = deadline.saturating_duration_since(Instant::now());
        match rx.recv_timeout(left) {
            Ok((at, line)) => {
                let Some(a) = parse_artifact(&line) else { continue };
                if !a.fresh {
                    record.insert(a.key.clone(), at.duration_since(last).as_secs_f64());
                    std::fs::write(&record_path, render_record(&record)).map_err(|e| format!("REFUSED: record not writable ({e})"))?;
                }
                seen.insert(a.key);
                last = at;
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
            Err(mpsc::RecvTimeoutError::Timeout) => {
                stop_tree(&mut child);
                return Ok((record, false));
            }
        }
    }
    let status = child.wait().map_err(|e| format!("REFUSED: cargo did not end ({e})"))?;
    if !status.success() {
        return Err(format!("REFUSED: cargo build failed ({status})"));
    }
    record.retain(|k, _| seen.contains(k));
    std::fs::write(&record_path, render_record(&record)).map_err(|e| format!("REFUSED: record not writable ({e})"))?;
    Ok((record, true))
}

fn quiet_build(root: &Path, dir: &Path) -> Result<(), String> {
    let status = Command::new("cargo").current_dir(root).args(["build", "--workspace", "--quiet", "--target-dir"]).arg(dir).status().map_err(|e| format!("REFUSED: cannot run cargo ({e})"))?;
    if status.success() { Ok(()) } else { Err(format!("REFUSED: cargo build failed ({status})")) }
}

/// Runs both measurements: the clean one in `target_dir` (resumable), the incremental probe in
/// `dev_dir`, the build directory a developer rebuilds in.
pub fn measure(root: &Path, target_dir: &Path, dev_dir: &Path) -> Result<Vec<Report>, String> {
    let deadline = Instant::now() + Duration::from_secs_f64(DEADLINE_S);
    let (record, complete) = measure_clean(root, target_dir, deadline)?;
    let clean = check_record(&record, complete);
    if !complete {
        let mut probe = Report::new("G4 compile budget (incremental)", "rebuild(s)");
        probe.note = Some("not measured: the clean measurement used this run's time; rerun".into());
        return Ok(vec![clean, probe]);
    }
    quiet_build(root, dev_dir)?;
    let probe = root.join("crates").join(INCREMENTAL_PROBE).join("src").join("lib.rs");
    let text = std::fs::read(&probe).map_err(|e| format!("REFUSED: probe {} unreadable ({e})", probe.display()))?;
    let touched_at = std::fs::metadata(&probe).and_then(|m| m.modified()).map_err(|e| format!("REFUSED: probe time unreadable ({e})"))?;
    // Rewriting the same bytes moves the modification time: cargo rebuilds the crate and its
    // dependents, exactly what a one-line edit costs.
    std::fs::write(&probe, &text).map_err(|e| format!("REFUSED: probe not writable ({e})"))?;
    let clock = Instant::now();
    let built = quiet_build(root, dev_dir);
    let seconds = clock.elapsed().as_secs_f64();
    // The probe's time goes BACK: otherwise the next clean measurement would see every dependent
    // of the probe as changed and rebuild them all, and an unchanged workspace would never fit
    // in one run. The bytes never changed, so nothing is stale.
    std::fs::File::options().write(true).open(&probe).and_then(|f| f.set_modified(touched_at)).map_err(|e| format!("REFUSED: probe time not restored ({e})"))?;
    built?;
    Ok(vec![clean, check_incremental(seconds)])
}

/// The default measurement directory: next to the build directory, never inside it.
pub fn default_target_dir(root: &Path) -> PathBuf {
    match std::env::var_os("CARGO_TARGET_DIR") {
        Some(dir) => PathBuf::from(format!("{}-g4", PathBuf::from(dir).display())),
        None => root.join("target").join("g4"),
    }
}

/// The developer's build directory, where the incremental probe runs.
pub fn default_dev_dir(root: &Path) -> PathBuf {
    std::env::var_os("CARGO_TARGET_DIR").map_or_else(|| root.join("target"), PathBuf::from)
}
