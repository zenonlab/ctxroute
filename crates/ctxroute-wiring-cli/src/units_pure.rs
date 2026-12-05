//! Port of `service/render-units-pure.js`: the listening sockets of a supervisor unit rendered
//! from the resolved endpoints (systemd `ListenStream=` block, launchd `Listeners` array).
//! WARNING: the existing block is REPLACED where it stands, never appended to (two blocks would
//! open the union of both); a unit with nothing to render is a NAMED REFUSAL, never a guessed
//! insertion point; the plist value is DEPTH-counted, never lazily matched to a close tag.

use ctxroute_jsvalue::number_to_string;

/// One resolved endpoint, as `paths.httpListenEndpoints()` returns it.
pub struct Endpoint {
    pub host: String,
    pub port: f64,
}

fn refuse<T>(why: &str) -> Result<T, String> {
    Err(format!("ctxroute: cannot render the listening sockets \u{2014} {why}"))
}

/// JS `\s` (WhiteSpace plus LineTerminator), never `char::is_whitespace` (they differ on U+0085
/// and U+FEFF).
pub fn js_space(c: char) -> bool {
    u16::try_from(u32::from(c)).is_ok_and(ctxroute_jstext::is_js_whitespace)
}

fn blank(s: &str) -> bool {
    s.chars().all(js_space)
}

fn check(endpoints: &[Endpoint]) -> Result<(), String> {
    if endpoints.is_empty() {
        return refuse("no endpoint was given. The configuration always resolves at least one, so an empty list means the caller never asked `paths.httpListenEndpoints()`.");
    }
    Ok(())
}

fn port(e: &Endpoint) -> String {
    number_to_string(e.port)
}

/// `/^\s*ListenStream\s*=/`.
fn is_declaration(line: &str) -> bool {
    let rest = line.trim_start_matches(js_space);
    rest.strip_prefix("ListenStream").is_some_and(|r| r.trim_start_matches(js_space).starts_with('='))
}

/// `renderSystemdSocket(text, endpoints)`.
pub fn render_systemd_socket(text: &str, endpoints: &[Endpoint]) -> Result<String, String> {
    check(endpoints)?;
    if blank(text) {
        return refuse("the unit text is empty.");
    }
    let lines: Vec<&str> = text.split('\n').collect();
    let Some(first) = lines.iter().position(|l| is_declaration(l)) else {
        return refuse("this unit declares no `ListenStream=` at all. Refusing to guess where the listening sockets belong.");
    };
    let last = first + lines[first + 1..].iter().take_while(|l| is_declaration(l)).count();
    let rendered: Vec<String> = endpoints.iter().map(|e| format!("ListenStream={}:{}", e.host, port(e))).collect();
    let mut out: Vec<&str> = lines[..first].to_vec();
    out.extend(rendered.iter().map(String::as_str));
    out.extend(&lines[last + 1..]);
    Ok(out.join("\n"))
}

/// The first `<dict>` or `<array>` of `after`: (its start, the byte just past it, the tag).
fn first_open(after: &str) -> Option<(usize, usize, &'static str)> {
    let found = ["dict", "array"].into_iter().filter_map(|tag| after.find(&format!("<{tag}>")).map(|i| (i, i + tag.len() + 2, tag)));
    found.min_by_key(|(i, _, _)| *i)
}

/// Where the value opened at `from` closes (the byte just past its matching close tag).
fn close_of(after: &str, from: usize, tag: &str) -> Option<usize> {
    let (open, close) = (format!("<{tag}>"), format!("</{tag}>"));
    let mut depth = 1usize;
    let mut at = from;
    loop {
        let next_open = after[at..].find(&open).map(|i| at + i);
        let next_close = after[at..].find(&close).map(|i| at + i)?;
        match next_open {
            Some(o) if o < next_close => {
                depth += 1;
                at = o + open.len();
            }
            _ => {
                depth -= 1;
                at = next_close + close.len();
                if depth == 0 {
                    return Some(at);
                }
            }
        }
    }
}

/// `renderLaunchdPlist(text, endpoints)`.
pub fn render_launchd_plist(text: &str, endpoints: &[Endpoint]) -> Result<String, String> {
    check(endpoints)?;
    if blank(text) {
        return refuse("the plist text is empty.");
    }
    let key = "<key>Listeners</key>";
    let Some(at) = text.find(key) else {
        return refuse("this plist declares no `Listeners` socket entry. Either socket activation was removed on macOS \u{2014} a decision that belongs in its own document \u{2014} or the caller handed the wrong file.");
    };
    if text[at + key.len()..].contains(key) {
        return refuse("this plist declares `Listeners` twice. Two entries are two sockets sets, and which one launchd keeps is not ours to guess.");
    }
    let line_start = text[..at].rfind('\n').map_or(0, |i| i + 1);
    let before = &text[line_start..at];
    let indent = if blank(before) { before } else { "" };
    let inner = format!("{indent}    ");
    let after = &text[at + key.len()..];
    let Some((open_at, open_end, tag)) = first_open(after) else {
        return refuse("the `Listeners` key has no value element.");
    };
    let Some(end) = close_of(after, open_end, tag) else {
        return refuse(&format!("the `Listeners` <{tag}> is never closed."));
    };
    let entries: Vec<String> = endpoints
        .iter()
        .map(|e| {
            [
                format!("{inner}<dict>"),
                format!("{inner}    <key>SockNodeName</key>"),
                format!("{inner}    <string>{}</string>", e.host),
                format!("{inner}    <key>SockServiceName</key>"),
                format!("{inner}    <string>{}</string>", port(e)),
                format!("{inner}    <key>SockType</key>"),
                format!("{inner}    <string>stream</string>"),
                format!("{inner}    <key>SockFamily</key>"),
                format!("{inner}    <string>IPv4</string>"),
                format!("{inner}</dict>"),
            ]
            .join("\n")
        })
        .collect();
    let value = format!("{indent}<array>\n{}\n{indent}</array>", entries.join("\n"));
    // `after.slice(0, opens.index).replace(/[^\n]*$/, '')`: what follows the key, cut after its
    // last newline (the value's own line is rewritten whole).
    let lead = &after[..open_at];
    let lead = &lead[..lead.rfind('\n').map_or(0, |i| i + 1)];
    Ok(format!("{}{lead}{value}{}", &text[..at + key.len()], &after[end..]))
}
