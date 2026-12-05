//! Differential against Node's `crypto.createHash('sha256')` over every length from 0 to 1,100
//! bytes (all padding cases, several blocks) of deterministic pseudo-random data. Needs `node` on
//! the PATH; without it the test says so and fails (a differential that cannot run is not green).

use ctxroute_sha256::hex;
use std::io::Write;
use std::process::{Command, Stdio};

const MAX_LEN: usize = 1100;

fn data() -> Vec<u8> {
    let mut x: u32 = 0x9e37_79b9;
    (0..MAX_LEN)
        .map(|_| {
            x ^= x << 13;
            x ^= x >> 17;
            x ^= x << 5;
            (x >> 24) as u8
        })
        .collect()
}

#[test]
fn sha256_equals_node_crypto_on_every_length_up_to_1100() {
    let script = "const c=require('crypto');let b=Buffer.alloc(0);process.stdin.on('data',d=>b=Buffer.concat([b,d]));\
        process.stdin.on('end',()=>{const o=[];for(let n=0;n<=b.length;n++)o.push(c.createHash('sha256').update(b.subarray(0,n)).digest('hex'));process.stdout.write(o.join('\\n'))});";
    let mut child = Command::new("node")
        .args(["-e", script])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("node must be on the PATH for this differential");
    let input = data();
    child.stdin.take().expect("stdin").write_all(&input).expect("write to node");
    let out = child.wait_with_output().expect("node output");
    assert!(out.status.success(), "node failed");
    let node: Vec<String> = String::from_utf8(out.stdout).expect("utf8").lines().map(String::from).collect();
    assert_eq!(node.len(), MAX_LEN + 1, "anti-vacuity: one Node digest per length");
    for (n, want) in node.iter().enumerate() {
        assert_eq!(&hex(&input[..n]), want, "length {n}");
    }
}
