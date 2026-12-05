//! The doctor's decisions with no I/O: deploy and production drift, harness conformance, the
//! wiring read as text (hooks wired, frame coherence, bandwidth, wired files, lane coherence),
//! and what a reduced run did not measure. "I could not measure" is never "it is healthy".
#![forbid(unsafe_code)]

pub mod canary;
pub mod conformance;
pub mod deploy;
pub mod findings;
pub mod hooks;
pub mod notice;
pub mod scan;
