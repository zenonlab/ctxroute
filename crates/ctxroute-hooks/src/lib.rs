//! The hook bodies and their shells (ports of `src/guard-core.js`, `src/client-core.js` and
//! `src/hooks/*`): each shell reads its payload, calls ONE shared body and speaks its harness's
//! dialect; no body knows a harness.

#![forbid(unsafe_code)]

pub mod canary_check;
pub mod cli;
pub mod client;
pub mod daemon_ensure;
pub mod gate;
pub mod mod_endpoint;
pub mod guard;
pub mod reset;
pub mod session;
pub mod shells;
pub mod state_client;
pub mod turn_count;
