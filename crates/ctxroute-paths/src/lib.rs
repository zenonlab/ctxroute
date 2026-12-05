//! Every runtime address of ctxroute, declared once: the data directories, the listening
//! endpoint and the config file. `declared` holds the pure decisions; the module that reads the
//! config and the process arguments is the only caller.
#![forbid(unsafe_code)]

pub mod absolute;
pub mod declared;
pub mod nodepath;
pub mod runtime;
