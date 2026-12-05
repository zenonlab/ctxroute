//! The daemon's decisions with no I/O: lifecycle mode and idle window, supervisor probe, the
//! accept-queue and HTTP/2-preface diagnoses, the serving pool, the stale-code verdict.
#![forbid(unsafe_code)]

pub mod lifecycle;
pub mod listen;
pub mod pool;
pub mod stale;
