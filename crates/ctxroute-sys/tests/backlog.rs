//! The listening queue is as deep as declared: a socket listening with backlog 65535 that never
//! accepts still queues 400 connections. Windows caps a plain backlog at 200 (decision D52);
//! Linux caps at its `somaxconn`, 4096 on current kernels; macOS caps at `kern.ipc.somaxconn`,
//! 128 by default, so it is asked for 100 only (the kernel's own ceiling, the same for Node).

use std::net::{SocketAddr, TcpStream};

#[test]
fn queue_holds_beyond_two_hundred() {
    let addr: SocketAddr = "127.0.0.1:0".parse().unwrap();
    let listener = ctxroute_sys::net::tcp_listen(&addr, 65535).expect("listen");
    let port = listener.local_addr().unwrap().port();
    let mut held = Vec::new();
    let wanted = if cfg!(target_os = "macos") { 100 } else { 400 };
    for i in 0..wanted {
        match TcpStream::connect(("127.0.0.1", port)) {
            Ok(s) => held.push(s),
            Err(e) => panic!("assert: connection {i} refused with nobody accepting ({e}): the queue is shallower than declared"),
        }
    }
    assert_eq!(held.len(), wanted);
}
