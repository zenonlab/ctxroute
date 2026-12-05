//! The engine's matching SOURCES beyond `file` (ports of `src/sources/tool.js`, `mcp.js`,
//! `skill.js` and `session.js`) and the corpus loader (`src/loader.js`).
//! A source answers "which docs", it decides nothing and resolves no setting: it POSES an entry (`declFor` = `ctxroute_frontmatter::pose_settings`) and the gate resolves.
//! WARNING: pure, no harness dialect, no I/O; reading a doc or a skill body is the adapter's job.
#![forbid(unsafe_code)]

pub mod loader;
pub mod mcp;
pub mod session;
pub mod skill;
pub mod tool;

pub use ctxroute_frontmatter::pose_settings as decl_for;
