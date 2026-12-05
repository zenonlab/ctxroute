//! Port of `src/hooks/canary-check.js` (UserPromptSubmit): reads the END of the transcript (at
//! most `BYTE_WINDOW` bytes), counts OUR marks, reads OUR emission counter, and writes the
//! verdict to `state/canary.json` (temporary file, then rename).
//! WARNING: the alarm never rides the tested pipe: an injection would die with what it reports.
//! The verdict goes to a FILE read by a displayer outside the framework, and the hook prints
//! nothing. Silent when healthy.
//! WARNING: `tailleTranscript` is -1 when the size cannot be measured, never 0 (0 is a real
//! size). Fail-open: any failure is journaled and the previous verdict stays.

use std::io::{Read, Seek, SeekFrom};

use ctxroute_doctor_model::canary::{BYTE_WINDOW, count_injections, verdict};
use ctxroute_jsops::prop;
use ctxroute_journal::{ErrorInfo, Writer};
use ctxroute_jsvalue::{JsStr, JsValue, object, quote};
use ctxroute_paths::runtime::{Host, state_dir};
use ctxroute_pretool::emission::emission_count;
use ctxroute_store::disk::DiskStore;
use ctxroute_store::resolve::Resolved;

const HOOK: &str = "canary-check";

/// `readQueue(file)`: the last `BYTE_WINDOW` bytes, decoded as UTF-8 with replacement.
pub fn read_queue(file: &str) -> Result<JsStr, ErrorInfo> {
    let size = std::fs::metadata(file).map_err(|e| ErrorInfo::from_io(&e, "stat", file))?.len();
    let take = BYTE_WINDOW.min(size);
    if take == 0 {
        return Ok(JsStr::new());
    }
    let mut f = std::fs::File::open(file).map_err(|e| ErrorInfo::from_io(&e, "open", file))?;
    let mut buf = vec![0u8; take as usize];
    f.seek(SeekFrom::Start(size - take)).and_then(|_| f.read_exact(&mut buf)).map_err(|e| ErrorInfo::from_io(&e, "read", file))?;
    Ok(JsStr::from(String::from_utf8_lossy(&buf).as_ref()))
}

/// `run(data)`.
pub fn run(h: &Host, writer: &Writer, data: &JsValue) -> Result<(), ErrorInfo> {
    let transcript = match prop(data, &"transcript_path".into()) {
        JsValue::String(s) if !s.is_empty() => s.to_utf8_lossy(),
        _ => return Ok(()),
    };
    let injections = count_injections(&read_queue(&transcript)?);
    let scope = JsValue::String(ctxroute_lib::scope_id(&prop(data, &"session_id".into()), &prop(data, &"agent_id".into())));
    let disk = DiskStore { host: h, writer };
    let emissions = emission_count(&scope, &Resolved::Disk(&disk));
    let v = verdict(&JsValue::Number(emissions), &JsValue::Number(injections as f64));
    let size = std::fs::metadata(&transcript).map_or(-1.0, |m| m.len() as f64);
    let fail = |error: String| ErrorInfo { error, code: None, at: None };
    let folder = state_dir(h).map_err(fail)?;
    let folder_s = folder.to_utf8_lossy();
    std::fs::create_dir_all(&folder_s).map_err(|e| ErrorInfo::from_io(&e, "mkdir", &folder_s))?;
    let health = h.resolve(&[&folder, &"canary.json".into()]).to_utf8_lossy();
    let tmp = format!("{health}.tmp");
    let read = if size < 0.0 { -1.0 } else { (BYTE_WINDOW as f64).min(size) };
    let n = JsValue::Number;
    let record = object(vec![
        ("verdict", v.into()),
        ("emissions", n(emissions)),
        ("injections", n(injections as f64)),
        ("timestamp", n(ctxroute_time::now_ms() as f64)),
        ("transcript", JsValue::from(transcript.as_str())),
        ("tailleTranscript", n(size)),
        ("octetsLus", n(read)),
        ("scope", scope),
    ]);
    std::fs::write(&tmp, quote(&record)).map_err(|e| ErrorInfo::from_io(&e, "open", &tmp))?;
    std::fs::rename(&tmp, &health).map_err(|e| ErrorInfo::from_io(&e, "rename", &tmp))
}

/// The shell: run, journal a failure, print nothing.
pub fn canary_check(h: &Host, writer: &Writer, data: &JsValue) -> Option<String> {
    if let Err(e) = run(h, writer, data) {
        writer.hook_error(HOOK, &e);
    }
    None
}
