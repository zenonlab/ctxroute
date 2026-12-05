//! The harness roots, a closed registry: each has ONE accessor (absolute, anchored at the home,
//! overridable by its test-reserved variable) and, when the address is ever PUBLISHED, a second
//! projection that is relative, POSIX and home-free (`*_label`).
//! WARNING: never emit an absolute root into a tag, a message or a doc: it carries the real
//! home, and this repository is public.

use ctxroute_jsvalue::JsStr;

use super::Host;

pub const FLEET_SEGMENTS: [&str; 2] = [".claude", "hooks"];
pub const TRANSCRIPT_SEGMENTS: [&str; 2] = [".claude", "projects"];
pub const SKILL_SEGMENTS: [&str; 2] = [".claude", "commands"];
pub const SECRET_SEGMENTS: [&str; 2] = [".claude", "secrets"];

/// `harnessRoots()`: name and segments, in declaration order.
pub const HARNESS_ROOTS: [(&str, [&str; 2]); 4] = [("fleetHooksDir", FLEET_SEGMENTS), ("transcriptsDir", TRANSCRIPT_SEGMENTS), ("skillsDir", SKILL_SEGMENTS), ("secretsDir", SECRET_SEGMENTS)];

fn under_home(h: &Host, env: &str, segments: [&str; 2]) -> JsStr {
    h.var(env).unwrap_or_else(|| {
        let parts: Vec<JsStr> = segments.iter().map(|p| JsStr::from(*p)).collect();
        let mut all = vec![&h.home];
        all.extend(parts.iter());
        h.join(&all)
    })
}

pub fn fleet_hooks_dir(h: &Host) -> JsStr {
    under_home(h, "CTXROUTE_FLEET_HOOKS_DIR", FLEET_SEGMENTS)
}

pub fn fleet_hooks_label() -> String {
    FLEET_SEGMENTS.join("/")
}

pub fn transcripts_dir(h: &Host) -> JsStr {
    under_home(h, "CTXROUTE_TRANSCRIPTS_DIR", TRANSCRIPT_SEGMENTS)
}

pub fn skills_dir(h: &Host) -> JsStr {
    under_home(h, "CTXROUTE_SKILLS_DIR", SKILL_SEGMENTS)
}

pub fn secrets_dir(h: &Host) -> JsStr {
    under_home(h, "CTXROUTE_SECRETS_DIR", SECRET_SEGMENTS)
}

pub fn secrets_label() -> String {
    SECRET_SEGMENTS.join("/")
}

/// The file docs hang beneath the fleet root.
pub fn file_docs_dir(h: &Host) -> JsStr {
    h.var("CTXROUTE_FILEDOCS_DIR").unwrap_or_else(|| h.join(&[&fleet_hooks_dir(h), &JsStr::from("docs")]))
}
