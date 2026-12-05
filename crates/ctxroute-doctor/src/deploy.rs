//! `ctxroute deploy --deployed <ABSOLUTE dir>` (port of `tools/deploy.js`): RECONCILES the
//! deployed copy FROM the working tree. It decides NOTHING: it measures three facts (`git status
//! --porcelain`, the fast suite's exit code, the deployed-drift verdict of the SAME scan the
//! doctor uses), hands them to `plan_deploy`, EXECUTES its plan (a byte copy of the exact drifted
//! paths, never "copy everything"), then RE-RUNS the judge (`doctor --deployed`) and requires it
//! green: a copy that leaves the judge red reconciled nothing.
//! WARNING: `--deployed` is REQUIRED here (a deploy with nothing to deploy TO is meaningless).
//! The suite is `package.json`'s OWN `scripts.test`, its first word resolved to the local
//! package's `bin` file and run by `node` DIRECTLY (never a shell, forbidden for every layer).

use ctxroute_doctor_model::deploy::{DEPLOYED_FLAG, deployed_argument, deployed_drift_verdict, plan_deploy};
use ctxroute_jsops::{to_js_string, truthy};
use ctxroute_jsvalue::{JsStr, JsValue, object, parse};
use ctxroute_paths::runtime::Host;
use std::io::Write;
use std::path::Path;

fn say(text: &str) {
    let mut o = std::io::stdout().lock();
    let _ = o.write_all(text.as_bytes());
    let _ = o.flush();
}

/// `fail(message)`: the named refusal, exit 1.
fn fail(message: &str) -> i32 {
    let _ = std::io::stderr().lock().write_all(format!("ctxroute deploy REFUSED: {message}\n").as_bytes());
    1
}

fn read_json(path: &Path) -> JsValue {
    std::fs::read(path).ok().and_then(|b| parse(&JsStr::from(String::from_utf8_lossy(&b).as_ref())).ok()).unwrap_or(JsValue::Undefined)
}

/// `resolveNodeBin(repoDir, name)`: the local package's declared `bin` file, if any.
fn node_bin(repo: &str, name: &str) -> Option<std::path::PathBuf> {
    let dir = Path::new(repo).join("node_modules").join(name);
    let mut bin = read_json(&dir.join("package.json")).field("bin").clone();
    if let JsValue::Object(o) = &bin {
        let named = o.get(&JsStr::from(name)).filter(|v| truthy(v)).cloned();
        bin = named.or_else(|| o.iter().next().map(|(_, v)| v.clone())).unwrap_or(JsValue::Undefined);
    }
    bin.as_str().map(|b| dir.join(b.to_utf8_lossy()))
}

/// `runFastSuite(repoDir)`: `None` when no `test` script exists, else whether it exited 0.
fn run_fast_suite(repo: &str) -> Option<bool> {
    let script = read_json(&Path::new(repo).join("package.json")).field("scripts").field("test").as_str().map(JsStr::trim)?;
    let words: Vec<String> = script.to_utf8_lossy().split(|c: char| c.len_utf16() == 1 && ctxroute_jstext::is_js_whitespace(c as u16)).filter(|w| !w.is_empty()).map(str::to_string).collect();
    let (name, rest) = words.split_first()?;
    let mut c = match node_bin(repo, name) {
        Some(bin) => {
            let mut c = crate::quiet_command("node");
            c.arg(bin);
            c
        }
        None => crate::quiet_command(name),
    };
    Some(c.args(rest).current_dir(repo).status().is_ok_and(|s| s.code() == Some(0)))
}

pub fn run(h: &Host, args: &[String]) -> i32 {
    let repo = crate::repo_dir(h);
    let argv = JsValue::Array(args.iter().map(|a| JsValue::from(a.as_str())).collect());
    let dir = match deployed_argument(&argv, &|p| h.is_absolute(p)) {
        Err(e) => return fail(&e),
        Ok(None) => {
            return fail(&format!(
                "the launch argument \"{DEPLOYED_FLAG}\" is REQUIRED here (unlike the doctor's opt-in flag, a deploy with nothing to deploy TO is meaningless). Usage: node tools/deploy.js {DEPLOYED_FLAG} C:/absolute/path/to/ctxroute-release"
            ));
        }
        Ok(Some(d)) => d.to_utf8_lossy(),
    };
    if !std::fs::metadata(&dir).is_ok_and(|m| m.is_dir()) {
        return fail(&format!("{DEPLOYED_FLAG} points at a directory that does not exist (or is not a directory): {dir} \u{2014} nothing was compared, nothing was copied."));
    }
    let status = match crate::scan::git(&repo, &["status", "--porcelain"]) {
        Ok(s) => s,
        Err(e) => return fail(&format!("git status failed in {repo}: {e}.")),
    };
    let dirty: Vec<JsValue> = status.split('\n').filter(|l| !JsStr::from(*l).is_blank()).map(JsValue::from).collect();
    say("ctxroute deploy: running the fast test suite (npm test)...\n");
    let Some(suite_ok) = run_fast_suite(&repo) else {
        return fail(&format!("{repo} has no \"test\" script in package.json \u{2014} nothing to vouch for a deploy with."));
    };
    let entries = match crate::scan::scan(&repo, &dir) {
        Ok((_, entries)) => entries,
        Err(e) => return fail(&format!("git ls-files (the AUTHORITY for the src/ scope) failed in {repo}: {e}.")),
    };
    let verdict = deployed_drift_verdict(&JsValue::Array(entries));
    let plan = plan_deploy(&object(vec![("dirtyPaths", JsValue::Array(dirty)), ("suiteOk", JsValue::Bool(suite_ok)), ("verdict", verdict)]));
    let text = |k: &str| to_js_string(plan.field(k)).to_utf8_lossy();
    match text("action").as_str() {
        "refuse" => return fail(&format!("{} \u{2014} {}", text("reason"), text("detail"))),
        "nothing" => say("ctxroute deploy: the deployed copy already matches the working tree \u{2014} nothing to copy.\n"),
        _ => {
            let paths = plan.field("paths").items();
            for rel in paths {
                let rel = to_js_string(rel).to_utf8_lossy();
                let to = Path::new(&dir).join(&rel);
                let copied = to.parent().map_or(Ok(()), std::fs::create_dir_all).and_then(|()| std::fs::copy(Path::new(&repo).join(&rel), &to));
                if let Err(e) = copied {
                    let _ = std::io::stderr().lock().write_all(format!("{e}\n").as_bytes());
                    return 1;
                }
                say(&format!("ctxroute deploy: copied {rel}\n"));
            }
            say(&format!("ctxroute deploy: reconciled {} file(s).\n", paths.len()));
        }
    }
    say("ctxroute deploy: re-running the judge (doctor.js --deployed)...\n");
    let judge = std::env::current_exe().ok().and_then(|exe| crate::quiet_command(&exe.to_string_lossy()).args(["doctor", "--deployed", &dir]).current_dir(&repo).output().ok());
    let green = judge.as_ref().is_some_and(|o| o.status.code() == Some(0));
    if let Some(o) = &judge {
        say(&String::from_utf8_lossy(&o.stdout));
        let _ = std::io::stderr().lock().write_all(&o.stderr);
    }
    if !green {
        return fail("the judge is NOT green after reconciliation \u{2014} see its output above. Deployment did not converge.");
    }
    say("ctxroute deploy: done \u{2014} the judge confirms 0 problem(s).\n");
    0
}
