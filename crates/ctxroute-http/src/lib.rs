//! HTTP/1.1, written here (zero external crate, decision D1), over the kernel streams the
//! framework speaks on: a Windows named pipe, a Unix socket (Linux abstract or file). Today the
//! client half (port of the wire of `src/hooks/state-client.js`); the server half arrives with the
//! daemon (P8).
//! WARNING: no timer anywhere in this crate: a missing pipe or a dead socket is an IMMEDIATE
//! kernel fact (ENOENT, ECONNREFUSED), and a delay used as a verdict is the defect the kernel
//! lane removes.

#![forbid(unsafe_code)]

pub mod client;
pub mod server;
pub mod transport;
