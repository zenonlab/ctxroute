//! The stale-code verdict (port of `src/stale-code-pure.js`): the daemon never serves code that
//! differs from the disk. Each observation compares what this process loaded with what the disk
//! holds now; nothing recorded at all is STALE (the process cannot vouch for a single byte).
//! Decision D5: in Rust the observed file is the running executable (and nothing else), not a
//! tree of JS modules; the verdict and the watched-directory derivation are the same.

pub const NOTHING_RECORDED: &str = "no module was recorded: the load hook was never installed, so this process cannot vouch for a single byte of its own code";

/// One file: what was loaded, what the disk holds now (`None` = gone), or why it is unreadable.
#[derive(Clone, Debug, PartialEq)]
pub struct Observation {
    pub file: String,
    pub recorded: Option<String>,
    pub current: Option<String>,
    pub error: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Verdict {
    pub stale: bool,
    pub checked: usize,
    pub reasons: Vec<String>,
}

fn sort_js(list: &mut [String]) {
    list.sort_by(|a, b| a.encode_utf16().cmp(b.encode_utf16()));
}

pub fn verdict(observations: &[Observation]) -> Verdict {
    if observations.is_empty() {
        return Verdict { stale: true, checked: 0, reasons: vec![NOTHING_RECORDED.into()] };
    }
    let mut reasons: Vec<String> = observations
        .iter()
        .filter_map(|o| match (&o.error, &o.current) {
            (Some(e), _) => Some(format!("{}: UNREADABLE now ({e})", o.file)),
            (None, None) => Some(format!("{}: GONE from disk", o.file)),
            (None, Some(now)) if Some(now) != o.recorded.as_ref() => Some(format!("{}: content DIFFERS from the bytes this process compiled", o.file)),
            _ => None,
        })
        .collect();
    sort_js(&mut reasons);
    Verdict { stale: !reasons.is_empty(), checked: observations.len(), reasons }
}

pub fn in_scope(file: &str) -> bool {
    !file.is_empty() && !file.contains("node_modules")
}

/// The directory of a path (either separator), `None` for a bare or root-level name.
pub fn dir_of(file: &str) -> Option<&str> {
    let cut = file.rfind(['/', '\\'])?;
    (cut >= 1).then(|| &file[..cut])
}

/// The directories to watch: one per in-scope file's directory, sorted, without repeats.
pub fn watched_dirs(files: &[String]) -> Vec<String> {
    let mut dirs: Vec<String> = files.iter().filter(|f| in_scope(f)).filter_map(|f| dir_of(f)).map(String::from).collect();
    sort_js(&mut dirs);
    dirs.dedup();
    dirs
}
