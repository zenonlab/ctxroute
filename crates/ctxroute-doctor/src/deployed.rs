//! `--deployed <ABSOLUTE dir>` (port of `checkDeployed`, tools/doctor.js): are the bytes ACTUALLY
//! serving production the ones this repository describes? A delivery is a gesture the operator
//! chooses, so the two CAN diverge in silence; every other check proves the engine decides right,
//! this one alone looks at the deployed copy.
//! WARNING: "I could not measure" is never "it matches": an absent directory, an unreadable
//! `git ls-files` and an empty scope are each a FAILED check, never a skip.
//! The repository compared is `CTXROUTE_REPO_DIR`, else the install root (D53), as in Node.

use ctxroute_doctor_model::deploy::deployed_drift_verdict;
use ctxroute_jsops::to_js_string;
use ctxroute_jsvalue::JsValue;
use ctxroute_paths::runtime::Host;

use crate::out::Out;

pub fn check_deployed(h: &Host, out: &mut Out, dir: &str) {
    out.say(&format!("\ndeployed drift ({dir}):"));
    if !std::fs::metadata(dir).is_ok_and(|m| m.is_dir()) {
        out.check(
            "the --deployed directory exists",
            false,
            &format!("--deployed points at a directory that does not exist (or is not a directory): {dir} \u{2014} nothing was compared. \"I could not measure\" is never \"it matches\"."),
        );
        return;
    }
    let repo = crate::repo_dir(h);
    let (rel, entries) = match crate::scan::scan(&repo, dir) {
        Ok(found) => found,
        Err(e) => {
            out.check("git ls-files (the AUTHORITY for the src/ scope) is readable", false, &format!("git ls-files failed in {repo}: {e}."));
            return;
        }
    };
    out.check(
        &format!("the src/ scope read from git ls-files is not empty ({} tracked path(s))", rel.len()),
        !entries.is_empty(),
        &format!("git ls-files src reported {} tracked path(s) but NONE could be read from the repo \u{2014} nothing was compared, and an unmeasured drift is never silently assumed healthy.", rel.len()),
    );
    if entries.is_empty() {
        return;
    }
    let v = deployed_drift_verdict(&JsValue::Array(entries));
    let state = to_js_string(v.field("state")).to_utf8_lossy();
    if state == "unmeasured" {
        out.check("the deployed copy matches the repo, file for file, line-ending NORMALISED", false, "internal error: entries were non-empty but the verdict came back unmeasured \u{2014} this should never happen.");
        return;
    }
    let count = to_js_string(v.field("count")).to_utf8_lossy();
    let paths: Vec<String> = v.field("paths").items().iter().map(|p| to_js_string(p).to_utf8_lossy()).collect();
    let detail = if state == "drift" {
        format!("DEPLOYED COPY DIVERGES from the repo on {}/{count} file(s): {}. Production is NOT running what this repository describes.", paths.len(), paths.join(", "))
    } else {
        "unmeasured \u{2014} see the floor check above.".to_string()
    };
    out.check(&format!("the deployed copy matches the repo, file for file, line-ending NORMALISED ({count} file(s) compared)"), state == "match", &detail);
}
