//! The write guard's body (port of `src/guard-core.js`), shared by every PostToolUse shell:
//! classify the written file (which corpus of the fleet?) and validate it with the ONE
//! validator of that corpus. Only the extraction of the paths from the tool input varies by
//! harness, and it stays in the shells.
//! WARNING: the validation is DELEGATED to ctxroute-frontmatter (`validate`, `validate_mcp`,
//! `validate_session`), never re-judged here: two pieces of code for one judgement drift.
//! WARNING: fully fail-open: an unreadable, deleted or foreign file is silence, and a failure of
//! the guard itself is said in the hooks journal; a hook never blocks the work over its own
//! breakdown.
//! WARNING: the core writes neither to stdout nor to the process: it RETURNS the verdict and the
//! shell, the only one that knows the dialect, emits it.

use ctxroute_journal::{ErrorInfo, Writer};
use ctxroute_jsops::to_js_string;
use ctxroute_jsvalue::{JsStr, JsValue, object};
use ctxroute_paths::runtime::{self, Host};

/// The three corpora a written doc may belong to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Mcp,
    Session,
    File,
}

/// `norm(s)`: `String(s)`, backslashes to slashes, lower case.
fn norm(s: &JsStr) -> JsStr {
    let slashed: Vec<u16> = s.units().iter().map(|&u| if u == u16::from(b'\\') { u16::from(b'/') } else { u }).collect();
    JsStr::from_units(slashed).to_lower_case()
}

fn under(p: &JsStr, dir: &JsStr) -> bool {
    let mut prefix = norm(dir);
    prefix.push_str(&JsStr::from("/"));
    p.starts_with(&prefix)
}

/// `docKind(filePath)`: the corpus of a written path, `None` when it is not a managed doc. The
/// order is Node's: the MCP folder, then the session folder, then the file docs.
pub fn doc_kind(h: &Host, file_path: &JsValue) -> Result<Option<Kind>, String> {
    let p = norm(&to_js_string(file_path));
    if !p.ends_with(&JsStr::from(".md")) {
        return Ok(None);
    }
    if under(&p, &runtime::docs_dir(h)?) {
        return Ok(Some(Kind::Mcp));
    }
    if under(&p, &runtime::session_docs_dir(h)?) {
        return Ok(Some(Kind::Session));
    }
    if under(&p, &runtime::file_docs_dir(h)) {
        return Ok(Some(Kind::File));
    }
    Ok(None)
}

/// `blockOutput(errs, filePath)`: the `decision: block` verdict, a dialect measured common to
/// every harness wired today (composed here, EMITTED by the shell).
pub fn block_output(errs: &[String], file_path: &JsValue) -> JsValue {
    let reason = format!(
        "[ctxroute] The doc you have just written is INVALID \u{2014} it would be dead/false in silence. Fix it NOW:\n- {}\nFile: {}",
        errs.join("\n- "),
        to_js_string(file_path).to_utf8_lossy()
    );
    object(vec![("decision", JsValue::from("block")), ("reason", JsValue::from(reason.as_str()))])
}

/// `run(filePaths)`: the verdict at the FIRST broken doc (one verdict per hook, the following
/// paths are not examined), `None` when nothing of the fleet is broken.
pub fn run(h: &Host, writer: &Writer, file_paths: &[JsValue]) -> Option<JsValue> {
    match first_broken(h, file_paths) {
        Ok(verdict) => verdict,
        Err(error) => {
            writer.hook_error("guard-core", &ErrorInfo { error, code: None, at: None });
            None
        }
    }
}

fn first_broken(h: &Host, file_paths: &[JsValue]) -> Result<Option<JsValue>, String> {
    for file_path in file_paths {
        let Some(kind) = doc_kind(h, file_path)? else { continue };
        // `fs.readFileSync(filePath, 'utf8')`: a path that is not a string, or a file that cannot
        // be read, is fail-open on THIS path only.
        let Some(text) = file_path.as_str().and_then(|p| (h.read)(p)) else { continue };
        let fm = ctxroute_frontmatter::parse(&JsValue::from(text.as_str())).data;
        // ONE VALIDATOR PER CORPUS, chosen by the folder (the folder IS the trigger).
        let errs = match kind {
            Kind::Mcp => ctxroute_frontmatter::validate_mcp(&fm),
            Kind::Session => ctxroute_frontmatter::validate_session(&fm),
            Kind::File => ctxroute_frontmatter::validate(&fm),
        };
        if !errs.is_empty() {
            return Ok(Some(block_output(&errs, file_path)));
        }
    }
    Ok(None)
}
