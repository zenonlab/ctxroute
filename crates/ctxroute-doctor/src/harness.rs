//! `doctor --harness <payload.json>` (port of `harnessConformance`, tools/doctor.js): ONE real
//! payload captured from an adopter's harness, judged supported / degraded (each point NAMED with
//! its consequence) / incompatible. The decision is `ctxroute-doctor-model::conformance`; here
//! only the file is read and the verdict printed.
//! WARNING: what a payload CANNOT prove is SAID (that the model consumes the context is proven in
//! real use, by the canary), never promised. An unreadable payload is a TOOL FAILURE, exit 2.

use ctxroute_doctor_model::conformance::{context_candidate_keys, conformance, share_support, wrap_up_support};
use ctxroute_jsops::{to_js_string, truthy};
use ctxroute_jsvalue::{JsStr, JsValue, parse, syntax_message};

use crate::out::Out;

fn text(v: &JsValue) -> String {
    to_js_string(v).to_utf8_lossy()
}

fn list(v: &JsValue) -> &[JsValue] {
    v.items()
}

/// `list.join(', ')`.
fn joined(items: &[JsValue]) -> String {
    ctxroute_jsops::join(items, &JsStr::from(", ")).to_utf8_lossy()
}

/// The exit code of the conformance mode.
pub fn run(out: &Out, file: &str) -> i32 {
    let payload = match ctxroute_wiring_cli::fsmsg::read_text(file) {
        Ok(raw) => {
            let t = JsStr::from(raw.as_str());
            match parse(&t) {
                Ok(v) => v,
                Err(_) => {
                    out.err(&format!("\u{1F6A8} TOOL FAILURE \u{2014} unreadable payload: {}", syntax_message(&t).unwrap_or_default()));
                    return 2;
                }
            }
        }
        Err(message) => {
            out.err(&format!("\u{1F6A8} TOOL FAILURE \u{2014} unreadable payload: {message}"));
            return 2;
        }
    };
    let r = conformance(&payload);
    out.log(&format!("\nHARNESS CONFORMANCE \u{2014} verdict: {}", text(r.field("verdict")).to_uppercase()));
    for c in list(r.field("required")) {
        let mark = if truthy(c.field("present")) { "\u{2713}" } else { "\u{2717} REQUIRED MISSING" };
        out.log(&format!("  {mark} {} \u{2014} {}", text(c.field("capability")), text(c.field("role"))));
    }
    let degradations = list(r.field("degradations"));
    if degradations.is_empty() {
        out.log("  \u{2713} every optional capability is present");
    }
    for d in degradations {
        out.log(&format!("  \u{26A0} {} ABSENT \u{2192} {}", text(d.field("capability")), text(d.field("degradation"))));
    }
    let candidates = list(r.field("candidateKeys"));
    if !candidates.is_empty() {
        out.log(&format!(
            "  \u{1F4CE} path-SHAPED keys unknown to the profile (candidates for `pathKeys` in harness-profile.js \u{2014} YOURS to decide, never guessed): {}",
            joined(candidates)
        ));
    }
    out.log("  \u{2139} this test proves the PRESENCE of the contract fields. That the injected context is CONSUMED by the model is proven in real use (canary).");
    out.log("\nOPTION wrapUp (experimental) \u{2014} needs a context sensor and an end-of-turn refusal:");
    let wrap = ctxroute_profile::harness_profile_value().field("WRAP_UP").clone();
    for s in list(&wrap_up_support(&wrap)) {
        let h = text(s.field("harness"));
        if truthy(s.field("supported")) {
            out.log(&format!("  \u{2713} {h}: supported, sensor = {}", text(s.field("sensor"))));
        } else {
            out.log(&format!("  \u{26A0} {h}: NOT supported \u{2014} no documented way for a hook to read how full the context is (the option stays absent there)"));
        }
    }
    out.log("\nPRESSURE words (`cost.share`, `gap.share`, `tiers`) \u{2014} need the compaction window:");
    let ratios = ctxroute_profile::harness_profile_value().field("CHARS_PER_TOKEN").clone();
    for s in list(&share_support(&wrap, &ratios)) {
        let h = text(s.field("harness"));
        if truthy(s.field("known")) {
            out.log(&format!("  \u{2713} {h}: the share of the window is known"));
        } else {
            out.log(&format!(
                "  \u{26A0} {h}: share UNKNOWN (missing: {}) \u{2192} those words stay inert there; `cost.gesture`/`session` and `gap.chars` still work",
                list(s.field("missing")).iter().map(text).collect::<Vec<_>>().join(", ")
            ));
        }
    }
    let ctx_keys = context_candidate_keys(&payload);
    if !list(&ctx_keys).is_empty() {
        out.log(&format!(
            "  \u{1F4CE} numeric fields that look like a context measurement in THIS payload (a sensor candidate \u{2014} yours to decide): {}",
            joined(list(&ctx_keys))
        ));
    }
    i32::from(text(r.field("verdict")) == "incompatible")
}
