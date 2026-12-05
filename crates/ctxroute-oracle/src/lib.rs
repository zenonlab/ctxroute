//! Drives `oracle/serve.mjs`: one Node process, one JSON line per call, values in the tagged
//! envelope that keeps `undefined`, NaN, the infinities, -0 and lone surrogates.
//! WARNING: without CTXROUTE_NODE_ORACLE (absolute path of the Node repository) the oracle
//! REFUSES; a differential that cannot run must fail, never pass.
#![forbid(unsafe_code)]

mod envelope;
pub mod testkit;

use ctxroute_jsvalue::{Indent, JsObject, JsStr, JsValue, parse, stringify};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

/// SameValue, deep: NaN equals NaN, -0 differs from 0, objects compare key by key IN ORDER.
/// WARNING: `==` on JsValue follows IEEE (NaN != NaN), so a differential comparing a NaN with
/// `assert_eq!` fails on equal values; compare through this, never through `==`.
pub fn same(a: &JsValue, b: &JsValue) -> bool {
    match (a, b) {
        (JsValue::Number(x), JsValue::Number(y)) => x.to_bits() == y.to_bits() || (x.is_nan() && y.is_nan()),
        (JsValue::Array(x), JsValue::Array(y)) => x.len() == y.len() && x.iter().zip(y).all(|(p, q)| same(p, q)),
        (JsValue::Object(x), JsValue::Object(y)) => {
            x.len() == y.len() && x.iter().zip(y.iter()).all(|((kp, p), (kq, q))| kp == kq && same(p, q))
        }
        _ => a == b,
    }
}

/// `assert!(same(left, right))` with both values shown on failure.
#[macro_export]
macro_rules! assert_same {
    ($left:expr, $right:expr $(, $($msg:tt)+)?) => {{
        let (l, r) = (&$left, &$right);
        let note: String = String::new() $(+ ": " + &format!($($msg)+))?;
        assert!($crate::same(l, r), "not the same value{note}\n  left: {l:?}\n right: {r:?}");
    }};
}

pub const NODE_REPO_ENV: &str = "CTXROUTE_NODE_ORACLE";

pub struct Oracle {
    child: Child,
    stdin: ChildStdin,
    stdout: BufReader<ChildStdout>,
    next_id: u64,
}

/// `oracle/serve.mjs` of this workspace.
fn script() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("oracle").join("serve.mjs")
}

impl Oracle {
    pub fn spawn() -> Result<Oracle, String> {
        let repo = std::env::var_os(NODE_REPO_ENV).ok_or(format!("REFUSED: {NODE_REPO_ENV} is not set"))?;
        if !Path::new(&repo).is_absolute() {
            return Err(format!("REFUSED: {NODE_REPO_ENV} must be an absolute path"));
        }
        let mut child = Command::new("node")
            .arg(script())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .map_err(|e| format!("REFUSED: cannot start node ({e})"))?;
        let stdin = child.stdin.take().ok_or("REFUSED: no stdin")?;
        let stdout = BufReader::new(child.stdout.take().ok_or("REFUSED: no stdout")?);
        Ok(Oracle { child, stdin, stdout, next_id: 0 })
    }

    /// Calls `name(...args)` in Node; Err carries Node's error message or a transport refusal.
    pub fn call(&mut self, name: &str, args: &[JsValue]) -> Result<JsValue, String> {
        self.next_id += 1;
        let mut req = JsObject::new();
        req.insert(JsStr::from("id"), JsValue::Number(self.next_id as f64));
        req.insert(JsStr::from("call"), JsValue::from(name));
        req.insert(JsStr::from("args"), JsValue::Array(args.iter().map(envelope::encode).collect()));
        let line = stringify(&JsValue::Object(req), Indent::None).ok_or("REFUSED: unencodable request")?;
        // WARNING: U+2028 and U+2029 MUST travel escaped (`\u2028`, the same JSON value): Node 24's
        // readline ends a line on them where Node 22's did not, so one request became three and
        // every later answer came out of order (measured 2026-11-27, Node 24.22.3 vs 22.23.4).
        let line = line.replace('\u{2028}', "\\u2028").replace('\u{2029}', "\\u2029");
        writeln!(self.stdin, "{line}").map_err(|e| format!("REFUSED: oracle stdin closed ({e})"))?;
        self.stdin.flush().map_err(|e| format!("REFUSED: oracle stdin ({e})"))?;
        let mut answer = String::new();
        self.stdout.read_line(&mut answer).map_err(|e| format!("REFUSED: oracle stdout ({e})"))?;
        if answer.is_empty() {
            // The exit status tells a crash (a code, a message on stderr) from a process killed from
            // outside (no code, nothing on stderr): seen once on 2026-12-03 under load, not reproduced.
            let status = self.child.wait().map_or_else(|e| format!("unknown ({e})"), |s| s.to_string());
            return Err(format!("REFUSED: the oracle exited ({status}; see its stderr)"));
        }
        let v = parse(&JsStr::from(answer.trim_end())).map_err(|e| format!("REFUSED: bad oracle line ({e:?})"))?;
        if v.get("id").and_then(JsValue::as_f64) != Some(self.next_id as f64) {
            return Err("REFUSED: oracle answer out of order".into());
        }
        match (v.get("ok"), v.get("err")) {
            (Some(ok), _) => Ok(envelope::decode(ok)),
            (_, Some(JsValue::String(e))) => Err(e.to_utf8_lossy()),
            _ => Err("REFUSED: oracle answer without ok or err".into()),
        }
    }
}

impl Drop for Oracle {
    fn drop(&mut self) {
        // Closing stdin ends the oracle's read loop; then reap it so no orphan stays behind.
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
