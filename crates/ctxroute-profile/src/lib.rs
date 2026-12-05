//! What the engine knows about a harness and about our own wire, as data: the harness dialect
//! (`harness-profile.js`), the derived observables registry (`derived-observables.js`) and the
//! protocol's route names (`protocol-routes-pure.js`).
//! WARNING: the engine never writes a harness field name or a route literal: it reads them here.
#![forbid(unsafe_code)]

mod derived;
mod export;
mod harness;

pub use derived::{DERIVED_NAMES, DERIVED_OBSERVABLES, DerivedObservable, command_cwd_candidates, command_path_candidates, derived_candidates};
pub use export::{derived_value, harness_profile_value, identity_value, routes_value};
pub use harness::*;

/// The five routes of this framework's wire protocol, ONE owner.
/// WARNING: `gate` is also the daemon's DEFAULT route, so a misspelt route elsewhere is ANSWERED
/// by the gate in silence: these names are decided here and nowhere else.
pub struct Routes {
    pub gate: &'static str,
    pub r#mod: &'static str,
    pub purge: &'static str,
    pub turn: &'static str,
    pub emit: &'static str,
}

pub const ROUTES: Routes = Routes { gate: "/pretool", r#mod: "/mod", purge: "/purge", turn: "/turn", emit: "/emit" };
