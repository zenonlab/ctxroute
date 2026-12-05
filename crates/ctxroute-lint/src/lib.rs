//! The fleet audits with no I/O: the lint of every doc's declaration and trigger, rule
//! collisions, AUTO doc facts and the reach of a widened `scope` over tool names. The shells
//! read the disk; these decide.
#![forbid(unsafe_code)]

pub mod collisions;
pub mod docfacts;
pub mod fleet;
pub mod reach;
