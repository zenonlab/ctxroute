//! `pid_is_dead` gives the verdict of Node's `process.kill(pid, 0)` (dead = ESRCH) on: this
//! process, a child that has exited, pids no process carries, and (Windows) the System process
//! that we may not touch. Needs `node` on the PATH.

use std::process::Command;

fn node_dead(pids: &[u32]) -> Vec<bool> {
    let list = pids.iter().map(u32::to_string).collect::<Vec<_>>().join(",");
    let script = format!("process.stdout.write([{list}].map(p=>{{try{{process.kill(p,0);return 'alive'}}catch(e){{return e.code}}}}).join(','))");
    let out = Command::new("node").args(["-e", &script]).output().expect("node must be on the PATH");
    String::from_utf8(out.stdout).expect("utf8").split(',').map(|c| c == "ESRCH").collect()
}

#[test]
fn pid_is_dead_equals_node_process_kill_zero() {
    let mut exited = Command::new(if cfg!(windows) { "cmd" } else { "true" });
    if cfg!(windows) {
        exited.args(["/C", "exit 0"]);
    }
    let mut child = exited.spawn().expect("spawn");
    let gone = child.id();
    child.wait().expect("wait");
    let mut pids = vec![std::process::id(), gone, 4_000_000, 3_999_999];
    if cfg!(windows) {
        pids.push(4);
    }
    let node = node_dead(&pids);
    assert_eq!(node.len(), pids.len(), "anti-vacuity");
    let ours: Vec<bool> = pids.iter().map(|p| ctxroute_sys::pid_is_dead(*p)).collect();
    assert_eq!(ours, node, "pids {pids:?}");
    assert!(!ours[0] && ours[1], "this process is alive and the exited child is dead");
}

#[test]
fn own_peak_memory_is_measured_where_wired() {
    if cfg!(any(windows, target_os = "linux")) {
        let (committed, working) = ctxroute_sys::own_peak_memory().expect("wired on this OS");
        assert!(committed > 0 && working > 0, "{committed} {working}");
    }
}
