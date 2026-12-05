//! The facts WE derive from a shell command (port of `src/derived-observables.js`): a REGISTRY,
//! so a new derived fact is one entry, zero engine line. Both read `/\bcd\s+["']?([^\s"'&;]+)["']?\s*(?:&&|;)/`.
//! WARNING: the regex is matched by hand; every quantifier of it is deterministic (the group
//! excludes what may follow it), so a single left-to-right pass per start position is exact.

use ctxroute_jstext::{JsStr, is_js_whitespace};

/// One derived observable: its name, the key family it reads WHOLE, its derivation and its
/// witness (a thunk: the reach table builds its cells from what it returns).
pub struct DerivedObservable {
    pub name: &'static str,
    pub from: &'static str,
    pub derive: fn(&JsStr) -> Vec<JsStr>,
    pub witness: fn() -> (&'static str, &'static str),
}

pub const DERIVED_OBSERVABLES: [DerivedObservable; 2] = [
    DerivedObservable { name: "commandCwd", from: "commandKeys", derive: command_cwd_candidates, witness: || ("cd /w/@@ && ls -la", "/w/@@") },
    DerivedObservable { name: "commandPaths", from: "commandKeys", derive: command_path_candidates, witness: || ("cd /w/@@ && ls", "/w/@@/ls") },
];

pub const DERIVED_NAMES: [&str; 2] = ["commandCwd", "commandPaths"];

fn is_word(u: u16) -> bool {
    u8::try_from(u).is_ok_and(|b| b.is_ascii_alphanumeric() || b == b'_')
}

fn is_quote(u: u16) -> bool {
    u == u16::from(b'"') || u == u16::from(b'\'')
}

/// The directory of the FIRST `cd X &&` / `cd X;` of the command.
fn cd_target(command: &JsStr) -> Option<JsStr> {
    let u = command.units();
    let (c, d, amp, semi) = (u16::from(b'c'), u16::from(b'd'), u16::from(b'&'), u16::from(b';'));
    (0..u.len()).find_map(|start| {
        if u[start] != c || u.get(start + 1) != Some(&d) || (start > 0 && is_word(u[start - 1])) {
            return None;
        }
        let mut i = start + 2;
        let spaces = u[i..].iter().take_while(|&&x| is_js_whitespace(x)).count();
        if spaces == 0 {
            return None;
        }
        i += spaces;
        if u.get(i).is_some_and(|&x| is_quote(x)) {
            i += 1;
        }
        let group = u[i..].iter().take_while(|&&x| !is_js_whitespace(x) && !is_quote(x) && x != amp && x != semi).count();
        if group == 0 {
            return None;
        }
        let dir = JsStr::from_units(u[i..i + group].to_vec());
        i += group;
        if u.get(i).is_some_and(|&x| is_quote(x)) {
            i += 1;
        }
        i += u[i..].iter().take_while(|&&x| is_js_whitespace(x)).count();
        let ends = u.get(i) == Some(&semi) || (u.get(i) == Some(&amp) && u.get(i + 1) == Some(&amp));
        ends.then_some(dir)
    })
}

/// `[dir]` of the first `cd dir &&`, or nothing.
pub fn command_cwd_candidates(command: &JsStr) -> Vec<JsStr> {
    cd_target(command).into_iter().collect()
}

/// Every word after the first `&&` / `;`, glued to the `cd` directory (`dir/word`).
pub fn command_path_candidates(command: &JsStr) -> Vec<JsStr> {
    let Some(dir) = cd_target(command) else { return Vec::new() };
    let (amp, semi) = (u16::from(b'&'), u16::from(b';'));
    let u = command.units();
    let mut parts: Vec<JsStr> = Vec::new();
    let (mut from, mut i) = (0, 0);
    while i < u.len() {
        let cut = if u[i] == amp && u.get(i + 1) == Some(&amp) { 2 } else { usize::from(u[i] == semi) };
        if cut > 0 {
            parts.push(JsStr::from_units(u[from..i].to_vec()));
            i += cut;
            from = i;
        } else {
            i += 1;
        }
    }
    parts.push(JsStr::from_units(u[from..].to_vec()));
    let after = JsStr::join(&parts[1..], &JsStr::from(" "));
    let trimmed = after.trim();
    let mut words: Vec<JsStr> = Vec::new();
    let mut word: Vec<u16> = Vec::new();
    let mut in_space = false;
    for &x in trimmed.units() {
        if is_js_whitespace(x) {
            if !in_space {
                words.push(JsStr::from_units(std::mem::take(&mut word)));
            }
            in_space = true;
        } else {
            word.push(x);
            in_space = false;
        }
    }
    words.push(JsStr::from_units(word));
    words
        .into_iter()
        .map(|w| JsStr::concat(&[&dir, &JsStr::from("/"), &w]))
        .collect()
}

/// Every derived candidate of a command, registry order.
pub fn derived_candidates(command: &JsStr) -> Vec<JsStr> {
    DERIVED_OBSERVABLES.iter().flat_map(|o| (o.derive)(command)).collect()
}
