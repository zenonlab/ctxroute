//! The lane switch of the client shells (port of `clientLane` and `LANE_FLAG` from
//! `src/client-core.js`): a shell wired with `--client` asks the ONE process that owns the state
//! instead of opening the disk itself.
//! WARNING: the lane is an ARGUMENT, never an environment variable: env vars are inherited, and
//! one leak would make a spawned hook believe it is on the daemon lane, read an empty memory and
//! re-deliver every `once`, with no error anywhere. The wiring writes the flag; nothing inherits it.
//! WARNING: ONE word for the flag, here: four shells switch lanes, and four spellings would be a
//! silent split brain the day one is renamed.

use ctxroute_jsvalue::JsValue;

pub const LANE_FLAG: &str = "--client";

/// Where a client knocks: an explicit address (a test's own daemon), or `None` = the one
/// rendezvous of the install (`endpoint()`), the production case.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lane {
    pub socket_path: Option<String>,
}

/// `clientLane(argv)`: `None` = the spawn lane, today's behaviour. A token starting with `-` is
/// the NEXT flag, never an address (`--client --frame 3` must not knock on "--frame").
pub fn client_lane(argv: &[JsValue]) -> Option<Lane> {
    let flag = JsValue::from(LANE_FLAG);
    let i = argv.iter().position(|a| *a == flag)?;
    let address = argv.get(i + 1).and_then(JsValue::as_str).map(|s| s.to_utf8_lossy()).filter(|s| !s.is_empty() && !s.starts_with('-'));
    Some(Lane { socket_path: address })
}
