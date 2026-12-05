//! `parseArgs(argv)` of `tools/explain.js`: the flags, each read exactly as Node reads them (a
//! flag missing its value consumes nothing it should not, and an unparsable `--input` is the one
//! argument error).

use ctxroute_jsvalue::{JsObject, JsStr, JsValue, object, parse};

/// The parsed command line. `after` is `{ response }` once `--response` was given.
pub struct Args {
    pub tool_name: String,
    pub tool_input: JsValue,
    pub doc: Option<String>,
    pub json: bool,
    /// `None` = `--cwd` given without a value (Node's `undefined`).
    pub cwd: Option<String>,
    pub cwd_from_flag: bool,
    pub after: Option<JsValue>,
    /// `--pressure N%`: a SIMULATED share of the compaction window (this tool reads no state).
    pub pressure: Option<String>,
    pub bad: Option<&'static str>,
}

fn json(v: Option<&String>) -> Option<JsValue> {
    v.and_then(|t| parse(&JsStr::from(t.as_str())).ok())
}

pub fn parse_args(argv: &[String], cwd: String) -> Args {
    let mut a = Args { tool_name: String::new(), tool_input: JsValue::Object(JsObject::new()), doc: None, json: false, cwd: Some(cwd), cwd_from_flag: false, after: None, pressure: None, bad: None };
    let mut i = 0;
    while i < argv.len() {
        let v = argv.get(i + 1);
        match argv[i].as_str() {
            "--tool" => {
                a.tool_name = v.cloned().unwrap_or_default();
                i += 1;
            }
            "--input" => {
                match json(v) {
                    Some(x) => a.tool_input = x,
                    None => a.bad = Some("--input is not valid JSON"),
                }
                i += 1;
            }
            "--file" => {
                if a.tool_name.is_empty() {
                    a.tool_name = "Read".into();
                }
                a.tool_input = object(vec![("file_path", v.map_or(JsValue::Undefined, |p| JsValue::from(p.as_str())))]);
                i += 1;
            }
            "--doc" => {
                a.doc = v.cloned();
                i += 1;
            }
            "--cwd" => {
                a.cwd = v.cloned();
                a.cwd_from_flag = true;
                i += 1;
            }
            "--json" => a.json = true,
            "--pressure" => {
                // The pressure is NOT a payload field: production reads it from the state, so a
                // simulation of that state is a separate argument.
                if ctxroute_cost::percent(v.map(|t| JsValue::from(t.as_str())).as_ref()).is_none() {
                    a.bad = Some("--pressure expects a share like \"60%\" (0 < N <= 100)");
                } else {
                    a.pressure = v.cloned();
                }
                i += 1;
            }
            "--response" => {
                // JSON when it parses, the plain text otherwise, `undefined` when absent.
                let value = json(v).unwrap_or_else(|| v.map_or(JsValue::Undefined, |t| JsValue::from(t.as_str())));
                a.after = Some(object(vec![("response", value)]));
                i += 1;
            }
            _ => {}
        }
        i += 1;
    }
    a
}
