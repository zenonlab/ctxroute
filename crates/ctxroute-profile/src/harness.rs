//! The harness dialect as DATA (port of `src/harness-profile.js`): zero logic. Porting a harness
//! is an entry here, NEVER an engine line. Every value is doc-first and dated in the Node file;
//! the rationale stays there and in the docs, this is the same table, byte for byte.
//! WARNING: shell tools are DETECTED (a `command` parameter), never listed: a list is born stale.

/// The matching dialect: parameter names the language reads.
pub struct DefaultProfile {
    pub path_keys: &'static [&'static str],
    pub patch_tools: &'static [&'static str],
    pub command_keys: &'static [&'static str],
    /// Payload parameters: they TRANSPORT content and designate nothing (out of scope/exclude).
    pub content_keys: &'static [&'static str],
}

pub const DEFAULT_PROFILE: DefaultProfile = DefaultProfile {
    path_keys: &["file_path", "remotePath", "path", "cwd"],
    patch_tools: &["apply_patch"],
    command_keys: &["command"],
    content_keys: &["old_string", "new_string", "content", "body"],
};

/// A harness fact that is a number, or the honest word for why it is not.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Fact {
    Value(u32),
    /// The lane does not exist on this harness: there is no default to override.
    Absent,
    /// The lane exists and nobody has measured its default yet. Said, never guessed.
    Unmeasured,
}

pub const ABSENT: &str = "absent";
pub const UNMEASURED: &str = "unmeasured";

/// What a harness imposes when a wiring declares no timeout, in SECONDS.
pub struct HookTimeouts {
    pub harness: &'static str,
    pub command: Fact,
    pub http: Fact,
    /// Events whose default is LOWER than the handler default.
    pub events: &'static [(&'static str, u32)],
}

pub const HOOK_TIMEOUT_DEFAULTS: [HookTimeouts; 2] = [
    HookTimeouts { harness: "claudeCode", command: Fact::Value(60), http: Fact::Value(600), events: &[("UserPromptSubmit", 30), ("MessageDisplay", 10)] },
    HookTimeouts { harness: "codex", command: Fact::Unmeasured, http: Fact::Absent, events: &[] },
];

/// Characters one hook output may carry and still reach the agent's context (spill at ~14.8 KB
/// measured on Claude Code). WARNING: never infinity: an infinite budget removes the end seal.
pub const HOOK_OUTPUT_BUDGET: [(&str, Fact); 2] = [("claudeCode", Fact::Value(8000)), ("codex", Fact::Unmeasured)];

/// The harness's wall for one mod answer. NEVER a config key (operator decision, 2026-10-26).
pub const MOD_OUTPUT_BUDGET: [(&str, u32); 1] = [("claudeCode", 100_000)];

/// How a window observed in TOKENS becomes CHARACTERS, per harness, for the words that read a
/// share (`cost.share`, `gap`, `tiers`). `claudeCode` MEASURED with `/context` (2026-12-03).
/// WARNING: a harness absent here has NO share (those words stay inert), never a guessed ratio.
pub const CHARS_PER_TOKEN: [(&str, f64); 1] = [("claudeCode", 2.07)];

/// The measured ratio of `harness`, None when it has none.
pub fn chars_per_token(harness: &str) -> Option<f64> {
    CHARS_PER_TOKEN.iter().find(|(h, _)| *h == harness).map(|(_, r)| *r)
}

/// Where a harness says "the tool has answered", and where it puts the answer.
pub struct AfterAnswer {
    pub harness: &'static str,
    pub event_field: &'static str,
    pub event: &'static str,
    pub response_field: &'static str,
}

pub const AFTER_ANSWER: [AfterAnswer; 2] = [
    AfterAnswer { harness: "claudeCode", event_field: "hook_event_name", event: "PostToolUse", response_field: "tool_response" },
    AfterAnswer { harness: "codex", event_field: "hook_event_name", event: "PostToolUse", response_field: "tool_response" },
];

/// How an end of turn is refused, in the harness's own field names.
pub struct Forcing {
    pub decision_field: &'static str,
    pub block_value: &'static str,
    pub reason_field: &'static str,
    pub notice_field: &'static str,
}

const FORCING: Forcing = Forcing { decision_field: "decision", block_value: "block", reason_field: "reason", notice_field: "systemMessage" };

/// The `wrapUp` capabilities of a harness; `None` is the ABSENT word.
pub struct WrapUp {
    pub harness: &'static str,
    /// (kind, plugin, event) of the context sensor.
    pub sensor: Option<(&'static str, &'static str, &'static str)>,
    pub forcing: Forcing,
    /// Parameters a file-writing tool carries its path in.
    pub touch: Option<&'static [&'static str]>,
}

pub const WRAP_UP: [WrapUp; 2] = [
    WrapUp { harness: "claudeCode", sensor: Some(("mod", "mods/wrap-up-sensor", "session.measure")), forcing: FORCING, touch: Some(&["file_path", "notebook_path"]) },
    WrapUp { harness: "codex", sensor: None, forcing: FORCING, touch: None },
];

/// Where a harness writes an agent's identity. `sends_agent_id` is a MEASURED promise.
pub struct IdentityFields {
    pub harness: &'static str,
    pub id_field: &'static str,
    pub type_field: &'static str,
    pub sends_agent_id: bool,
}

pub const IDENTITY: [IdentityFields; 2] = [
    IdentityFields { harness: "claudeCode", id_field: "agent_id", type_field: "agent_type", sends_agent_id: true },
    IdentityFields { harness: "codex", id_field: "agent_id", type_field: "agent_type", sends_agent_id: true },
];
