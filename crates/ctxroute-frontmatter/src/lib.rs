//! The doc declares its own trigger (port of `src/frontmatter.js`): the reader, the setting
//! registry, the operator forms and the three validators.
//! WARNING: a DELIBERATE subset of YAML, never a YAML parser (anchors, implicit types and the
//! norway problem are an attack surface); TOTAL on any byte.
#![forbid(unsafe_code)]

mod forms;
mod parse;
mod registry;
mod validate;

pub use forms::{KEY_AXES, KEY_REMOVE, OPERATORS, RULE_KEYS, is_match_decl, is_rules_decl, keys_form_error, note_errors, operator_form_error, response_form_error, scope_form_error};
pub use parse::{Parsed, parse, parse_scalar};
pub use registry::{DRIFT_UNITS, Framework, LOCK, MODES, REGISTRY, Setting, TIER_SETTINGS, is_inline_json, pose_settings, setting, setting_errors, take_setting, tiers_form_error};
pub use validate::{INJECT, TRIGGERS, WILDCARD, known_keys, tool_list, validate, validate_mcp, validate_session};
