//! The I/O of the `wrapUp` option (ports of `src/hooks/wrap-up-observe.js`,
//! `src/hooks/wrap-up-touch.js`, `src/hooks/wrap-up-stop.js` and `src/judge-runner.js`): the
//! decisions stay in `ctxroute-wrapup`; this crate reads and writes the stores, runs the judges
//! and speaks Claude Code's end-of-turn dialect. `ctxroute hook` wires its shells.

#![forbid(unsafe_code)]

pub mod judge_runner;
pub mod wrap_up;
pub mod wrap_up_stop;
