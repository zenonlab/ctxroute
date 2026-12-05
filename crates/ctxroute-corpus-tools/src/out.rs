//! What one tool run produced: its two streams and its exit code, written by `main` at the end.
//! Building the output in memory keeps every tool a function the tests can call, and writes it
//! in one go (Node's `console.log` adds the trailing newline; `log`/`err` do the same).

use ctxroute_jsops::to_js_string;
use ctxroute_jsvalue::JsValue;

#[derive(Default, Debug, PartialEq)]
pub struct Out {
    pub stdout: String,
    pub stderr: String,
    pub code: i32,
}

impl Out {
    /// `console.log(text)`.
    pub fn log(&mut self, text: &str) {
        self.stdout.push_str(text);
        self.stdout.push('\n');
    }

    /// `console.error(text)`.
    pub fn err(&mut self, text: &str) {
        self.stderr.push_str(text);
        self.stderr.push('\n');
    }
}

/// `${v}` of a template literal.
pub fn js(v: &JsValue) -> String {
    to_js_string(v).to_utf8_lossy()
}
