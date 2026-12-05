//! `--codex-hooks <path>` and `--codex-config <path>` (port of `checkCodexWiring` and
//! `checkCodexFeatures`, tools/doctor.js). The Codex wiring is matched as TEXT on purpose: JSON
//! (hooks.json) AND TOML (config.toml / requirements.toml) with no dedicated parser, looking for
//! file references, never structure (it evolves with Codex; a rigid parse is a false negative).
//! WARNING: every pattern is Node's regular expression ported by hand on UTF-16 units (no regex
//! engine in this tree, decision D1); `codex_text` holds them, each with the expression it ports.
//! WARNING: `additionalContextLimit = 0` is judged PER BLOCK (split on `command`), never on the
//! whole file: one occurrence elsewhere would leave the other emitter mute, a false green.

use ctxroute_doctor_model::notice::codex_after_finding;
use ctxroute_jsops::{to_js_string, truthy};
use ctxroute_jsvalue::JsStr;
use ctxroute_paths::runtime::Host;

use crate::codex_text::{blocks, declares_limit_zero, line_is, path_prefixes, wires_protect_files};
use crate::out::Out;

const PATHS: [&str; 6] = ["codex-doc-inject.js", "codex-doc-write-guard.js", "ctxroute-reset.js", "session-inject.js", "turn-count.js", "canary-check.js"];

pub fn check_codex_wiring(h: &Host, out: &mut Out, hooks_path: &str) {
    out.say(&format!("\nCODEX wiring ({hooks_path}):"));
    let raw = match crate::waiter::read_through(h, out, hooks_path) {
        Ok(raw) => JsStr::from(raw.as_str()),
        Err(detail) => {
            out.check("Codex hooks config readable", false, &detail);
            return;
        }
    };
    let wired = |name: &str| raw.includes(&JsStr::from(name));
    let repo = JsStr::from(ctxroute_wiring_cli::generate::repo_root(h).as_str());
    let tools = h.join(&[&repo, &"tools".into()]).to_utf8_lossy();
    let expect_repo = |name: &str| {
        let ours = h.resolve(&[&repo, &"src".into(), &"hooks".into(), &name.into()]);
        let found = path_prefixes(&raw, name);
        !found.is_empty()
            && found.iter().all(|file| {
                let resolved = h.resolve(&[file]);
                resolved == ours && std::path::Path::new(&resolved.to_utf8_lossy()).exists()
            })
    };
    out.check("the CODEX shell (codex-doc-inject.js) is wired on PreToolUse", wired("codex-doc-inject.js"), "codex-doc-inject.js missing from the Codex wiring: NO doc injected on the Codex side, in silence.");
    let after = codex_after_finding(&raw, &"codex-doc-inject.js".into(), &crate::wiring::declared_bandwidth(h).1);
    if truthy(&after) {
        out.check(&to_js_string(after.field("name")).to_utf8_lossy(), truthy(after.field("ok")), &to_js_string(after.field("detail")).to_utf8_lossy());
    }
    out.check("the CODEX guard (codex-doc-write-guard.js) is wired on PostToolUse", wired("codex-doc-write-guard.js"), "codex-doc-write-guard.js missing: apply_patch writes without a real-time net.");
    out.check("the reset (ctxroute-reset.js, REUSED GATE) is wired on PreCompact", wired("ctxroute-reset.js"), "ctxroute-reset.js missing from the Codex wiring: no more re-injection after compaction, in silence.");
    out.check("the SESSION gate (session-inject.js, REUSED) is wired on SessionStart", wired("session-inject.js"), "session-inject.js missing from the Codex wiring: docs/session/ never injected on the Codex side.");
    out.check("the TURN gate (turn-count.js, REUSED) is wired on UserPromptSubmit", wired("turn-count.js"), "turn-count.js missing from the Codex wiring: driftUnit turn dead on the Codex side.");
    out.check(
        "the CANARY (canary-check.js, REUSED) is wired on UserPromptSubmit",
        wired("canary-check.js"),
        "canary-check.js missing from the Codex wiring: NO witness would see Codex stop consuming our injections. The framework would believe itself healthy on a harness gone mute.",
    );
    for name in PATHS {
        if wired(name) {
            out.check(&format!("the wired file exists and is THIS repo: {name}"), expect_repo(name), &format!("the Codex wiring points at a copy / a non-existent file for {name} (this repo: {tools})."));
        }
    }
    let blocs = blocks(&raw);
    for emitter in ["codex-doc-inject.js", "session-inject.js"] {
        if !wired(emitter) {
            continue;
        }
        let block = blocs.iter().find(|b| b.includes(&JsStr::from(emitter)));
        out.check(
            &format!("{emitter} declares additionalContextLimit = 0 (FULL delivery)"),
            block.is_some_and(declares_limit_zero),
            &format!("{emitter} is wired WITHOUT additionalContextLimit = 0: Codex applies its default of 2500 tokens, writes the surplus to disk and sends only a PREVIEW to the model, in SILENCE. Large docs and skills therefore never arrive whole on the Codex side."),
        );
    }
    out.check(
        "the old protect-files.js is NO LONGER wired on the Codex side (otherwise DOUBLE injection)",
        !wires_protect_files(&raw),
        "protect-files.js still wired in the Codex hooks AT THE SAME TIME as the shell: each doc arrives TWICE (DOUBLE injection).",
    );
}

pub fn check_codex_features(h: &Host, out: &mut Out, config_path: &str) {
    out.say(&format!("\nCODEX feature flag ({config_path}):"));
    let raw = match crate::waiter::read_through(h, out, config_path) {
        Ok(raw) => JsStr::from(raw.as_str()),
        Err(detail) => {
            out.check("Codex config readable", false, &detail);
            return;
        }
    };
    out.check(
        "[features].hooks = true is DECLARED (without it, NO Codex hook runs)",
        line_is(&raw, "hooks", Some("true")),
        "no `hooks = true` declaration in the Codex config: hooks are DISABLED, so no doc and no skill is injected on the Codex side \u{2014} and nothing reports it.",
    );
    out.check(
        "the old DEPRECATED flag `codex_hooks` is no longer declared",
        !line_is(&raw, "codex_hooks", None),
        "`codex_hooks` is still DECLARED: deprecated since Codex 0.146.0, replaced by `hooks`. Codex only announces it on stderr at startup (nothing is persisted) and will remove it: that day the whole Codex injection dies IN SILENCE. Rename it to `hooks = true`.",
    );
}
