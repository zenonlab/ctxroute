//! The journals' decisions with no I/O: the adopter's `logging` setting, the line format, the
//! rotation plan, the closed registry of journals and the daemon's lifecycle vocabulary. The
//! one writer stats, renames and appends; these decide.
#![forbid(unsafe_code)]

pub mod journals;
pub mod lifecycle;
pub mod settings;
