//! The facts the service installers and proofs read from the binary (`ctxroute wiring
//! service-facts | check-json | free-port`) as PROCESSES against what they read from `node`
//! before (decision D101): `node -p` over the oracle's `paths.httpEndpoint()` and
//! `lifecycle-pure.resolveMode(paths.httpLifecycle().lifecycle, ...)`, and `JSON.parse` of a file.
//! Equal: the value printed, and success against refusal (Node throws, exit 1; the binary refuses
//! by name, exit 2: a refusal is compared as a refusal, never as a code).

use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

mod common;
use common::Tree;

fn oracle() -> PathBuf {
    PathBuf::from(std::env::var(ctxroute_oracle::NODE_REPO_ENV).expect("REFUSED: CTXROUTE_NODE_ORACLE is not set"))
}

/// `(succeeded, stdout)`, the config and the port override given, every other CTXROUTE_ removed.
fn spawn(mut cmd: Command, base: &Path, port: Option<&str>) -> (bool, String) {
    for (k, _) in std::env::vars().filter(|(k, _)| k.starts_with("CTXROUTE_")) {
        cmd.env_remove(k);
    }
    cmd.env("CTXROUTE_CONFIG_PATH", base.join("config.json"));
    if let Some(p) = port {
        cmd.env("CTXROUTE_HTTP_PORT", p);
    }
    let out = cmd.stdin(Stdio::null()).output().expect("spawn");
    (out.status.success(), if out.status.success() { String::from_utf8_lossy(&out.stdout).into_owned() } else { String::new() })
}

fn node_expression(fact: &str) -> String {
    let src = oracle().join("src").to_string_lossy().replace('\\', "/");
    match fact {
        "host" | "port" => format!("require('{src}/paths.js').httpEndpoint().{fact}"),
        _ => format!(
            "const r=require('{src}/lifecycle-pure.js').resolveMode(require('{src}/paths.js').httpLifecycle().lifecycle,{{platform:process.platform,osVersion:require('os').version()}});if(r.refusal)throw new Error(r.refusal);r.mode"
        ),
    }
}

fn binary(args: &[&str]) -> Command {
    let mut c = Command::new(env!("CARGO_BIN_EXE_ctxroute"));
    c.arg("wiring").args(args);
    c
}

#[test]
fn service_facts_equal_node() {
    let base = std::env::temp_dir().join(format!("ctxroute-service-facts-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base).unwrap();
    let _tree = Tree(base.clone());
    let cases: [(&str, Option<&str>); 8] = [
        ("{}", None),
        (r#"{"http":{"host":"127.0.0.9","port":4711}}"#, None),
        ("{}", Some("5123")),
        (r#"{"http":{"lifecycle":"on-demand"}}"#, None),
        (r#"{"http":{"lifecycle":"login"}}"#, None),
        (r#"{"http":{"lifecycle":"auto"}}"#, None),
        (r#"{"http":{"lifecycle":"sometimes"}}"#, None),
        (r#"{"http":{"port":"nope"}}"#, None),
    ];
    let (mut values, mut refusals) = (0, 0);
    for (config, port) in cases {
        std::fs::write(base.join("config.json"), config).unwrap();
        for fact in ["host", "port", "lifecycle"] {
            let mut node = Command::new("node");
            node.arg("-p").arg(node_expression(fact));
            let expected = spawn(node, &base, port);
            let got = spawn(binary(&["service-facts", fact]), &base, port);
            assert_eq!(got, expected, "{fact} under {config} {port:?}");
            if got.0 { values += 1 } else { refusals += 1 }
        }
    }
    assert!(values >= 18 && refusals >= 2, "anti-vacuity: values {values}, refusals {refusals}");
    std::fs::write(base.join("config.json"), "{}").unwrap();
    let unknown = spawn(binary(&["service-facts", "colour"]), &base, None);
    assert!(!unknown.0, "an unknown fact is refused, never answered");
}

#[test]
fn check_json_equals_json_parse_and_free_port_is_free() {
    let base = std::env::temp_dir().join(format!("ctxroute-check-json-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base).unwrap();
    let _tree = Tree(base.clone());
    std::fs::write(base.join("config.json"), "{}").unwrap();
    for (i, body) in ["{}", "{\"hookSpecificOutput\":{\"additionalContext\":\"x\"}}", "", "{", "<html>", "[1,2]", "\u{feff}{}"].iter().enumerate() {
        let file = base.join(format!("answer-{i}.json"));
        std::fs::write(&file, body).unwrap();
        let mut node = Command::new("node");
        node.arg("-e").arg("JSON.parse(require('fs').readFileSync(process.argv[1], 'utf8'))").arg(&file);
        let expected = spawn(node, &base, None).0;
        let got = spawn(binary(&["check-json", &file.to_string_lossy()]), &base, None).0;
        assert_eq!(got, expected, "{body:?}");
    }
    let (ok, out) = spawn(binary(&["free-port"]), &base, None);
    let port: u16 = out.trim().parse().unwrap_or(0);
    assert!(ok && port > 0, "a port is printed: {out:?}");
    assert!(TcpStream::connect(("127.0.0.1", port)).is_err(), "nothing listens on the free port {port}");
}
