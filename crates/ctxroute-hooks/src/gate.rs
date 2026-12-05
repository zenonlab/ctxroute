//! The two PreToolUse gate shells (ports of `src/hooks/doc-inject.js` for Claude Code and
//! `src/hooks/codex-doc-inject.js` for Codex) and the client path of `src/client-core.js`. The
//! body is ctxroute-pretool's `run`, ONE for every harness; a shell keeps only its dialect and
//! the facts its harness declares (frames, budget, identity, the after-answer moment).
//! WARNING: Claude Code's frames come from the wiring (`--frame k --frames N`) and its invocation
//! id from `tool_use_id`, with `-after` for the second moment of one action; Codex declares one
//! command, no frames, and an optional `--budget`.
//! WARNING: on the client lane the daemon answers the FINISHED output object; when it cannot be
//! reached, the frame decides locally on the disk, which the daemon writes through: the same
//! memory, slower, never a second one.
//! WARNING: a payload Claude Code's shell cannot read (`data.tool_use_id` on null) leaves with
//! exit 0 and nothing journaled, as Node's error callback does; Codex's shell hands it to the
//! body, which journals it.

use ctxroute_adapters::Collect;
use ctxroute_category::Identity;
use ctxroute_corpus::Corpus;
use ctxroute_jsops::{prop, truthy};
use ctxroute_jsvalue::{JsStr, JsValue, quote};
use ctxroute_journal::Writer;
use ctxroute_paths::runtime::Host;
use ctxroute_pretool::output::{after_output, claude_output, context_output, deny_output, notice_output};
use ctxroute_pretool::run::{Io, Options, run};
use ctxroute_store::disk::DiskStore;
use ctxroute_store::resolve::Resolved;

use crate::client::client_lane;
use crate::state_client;

/// `require('harness-profile')[table][harness]`, read from the profile's own export.
fn profile(table: &str, harness: &str) -> JsValue {
    prop(&prop(&ctxroute_profile::harness_profile_value(), &table.into()), &harness.into())
}

type Dialect = fn(&JsValue, &JsStr, &JsStr) -> JsValue;

/// `doc-inject.js`'s `output`: the refusal, the notice, or the context with `allow`.
/// `codex-doc-inject.js`'s `output`: no `permissionDecision` outside a refusal.
fn codex_output(decision: &JsValue, full_doc: &JsStr, message: &JsStr) -> JsValue {
    if *decision == JsValue::from("deny") {
        return deny_output(full_doc);
    }
    if full_doc.is_empty() {
        return notice_output(message);
    }
    context_output(None, full_doc, message)
}

/// `pretool-core.run` over the disk pair, through `dialect`.
fn run_local(h: &Host, writer: &Writer, data: &JsValue, dialect: Dialect, o: &Options) -> Option<String> {
    let disk = DiskStore { host: h, writer };
    let store = Resolved::Disk(&disk);
    let mut corpus = Corpus::default();
    let mut io = Io { collect: Collect { host: h, corpus: &mut corpus, writer }, store: &store };
    let mut printed = None;
    run(&mut io, data, &mut |d, doc, msg| printed = Some(quote(&dialect(d, doc, msg))), o);
    printed
}

/// `doc-inject.js` (Claude Code, PreToolUse and, when wired, PostToolUse).
pub fn doc_inject(h: &Host, writer: &Writer, data: &JsValue) -> Option<String> {
    let after = ctxroute_lib::after_answer(data, &profile("AFTER_ANSWER", "claudeCode"));
    let dialect: Dialect = if after.is_some() { after_output } else { claude_output };
    if matches!(data, JsValue::Null | JsValue::Undefined) {
        return None;
    }
    let (frame, nb_frames) = ctxroute_lib::parse_frame_args(&JsValue::Array(h.argv.clone()));
    let id = prop(data, &"tool_use_id".into());
    let id = if id.as_str().is_some() { id } else { JsValue::from("") };
    let invocation = ctxroute_lib::moment_invocation(&id, after.as_ref().unwrap_or(&JsValue::Undefined));
    let o = Options {
        budget: profile("HOOK_OUTPUT_BUDGET", "claudeCode").as_f64(),
        nb_frames: Some(nb_frames),
        frame: Some(frame),
        invocation_id: invocation.as_str().cloned(),
        after: after.clone(),
        identity: Identity::from_value(&profile("IDENTITY", "claudeCode")),
        chars_per_token: ctxroute_profile::chars_per_token("claudeCode"),
        ..Options::default()
    };
    if let Some(lane) = client_lane(&h.argv) {
        let reply = state_client::ask(h, data, &JsValue::Number(frame), &JsValue::Number(nb_frames), lane.socket_path.as_deref()).ok()?;
        if let Some(response) = reply.response.filter(truthy) {
            return Some(quote(&response));
        }
    }
    run_local(h, writer, data, dialect, &o)
}

/// `codex-doc-inject.js` (Codex, one command declaration).
pub fn codex_doc_inject(h: &Host, writer: &Writer, data: &JsValue) -> Option<String> {
    let after = ctxroute_lib::after_answer(data, &profile("AFTER_ANSWER", "codex"));
    let dialect: Dialect = if after.is_some() { after_output } else { codex_output };
    let o = Options { budget: ctxroute_lib::declared_budget(&h.argv), after, identity: Identity::from_value(&profile("IDENTITY", "codex")), ..Options::default() };
    run_local(h, writer, data, dialect, &o)
}
