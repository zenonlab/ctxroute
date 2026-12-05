//! Std-only Rust source scanner shared by the gates.
//!
//! It blanks every comment and every literal body (newlines kept), so a gate that matches words
//! never fires on text inside a comment or a string. WARNING: The gates' own needles live in strings:
//! without this blanking, the gates crate would accuse itself.

/// A scanned source file.
pub struct Scanned {
    /// The source with comments and literal bodies replaced by spaces; line structure kept.
    pub code: String,
    /// Lines holding at least one code character.
    pub code_lines: usize,
    /// All lines of the source.
    pub total_lines: usize,
}

/// Scans one Rust source file.
pub fn scan(src: &str) -> Scanned {
    let ch: Vec<char> = src.chars().collect();
    let mut out = String::with_capacity(src.len());
    let mut i = 0;
    while i < ch.len() {
        let next = ch.get(i + 1).copied();
        i = match ch[i] {
            '/' if next == Some('/') => blank_line_comment(&ch, i, &mut out),
            '/' if next == Some('*') => blank_block_comment(&ch, i, &mut out),
            '"' => blank_string(&ch, i, &mut out),
            '\'' => char_or_lifetime(&ch, i, &mut out),
            'r' if raw_string_hashes(&ch, i).is_some() => blank_raw_string(&ch, i, &mut out),
            c => {
                out.push(c);
                i + 1
            }
        };
    }
    let code_lines = out.lines().filter(|l| !l.trim().is_empty()).count();
    Scanned { code: out, code_lines, total_lines: src.lines().count() }
}

/// One-based numbers of the lines where `word` appears as a whole identifier.
pub fn word_lines(code: &str, word: &str) -> Vec<usize> {
    let mut hits = Vec::new();
    for (n, line) in code.lines().enumerate() {
        let found = line.match_indices(word).any(|(at, _)| {
            let before = line[..at].chars().next_back();
            let after = line[at + word.len()..].chars().next();
            !before.is_some_and(is_ident) && !after.is_some_and(is_ident)
        });
        if found {
            hits.push(n + 1);
        }
    }
    hits
}

fn is_ident(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

fn blank(out: &mut String, c: char) {
    out.push(if c == '\n' { '\n' } else { ' ' });
}

fn blank_line_comment(ch: &[char], mut i: usize, out: &mut String) -> usize {
    while i < ch.len() && ch[i] != '\n' {
        out.push(' ');
        i += 1;
    }
    i
}

fn blank_block_comment(ch: &[char], mut i: usize, out: &mut String) -> usize {
    let mut depth = 0usize;
    while i < ch.len() {
        let next = ch.get(i + 1).copied();
        if ch[i] == '/' && next == Some('*') {
            depth += 1;
            out.push_str("  ");
            i += 2;
        } else if ch[i] == '*' && next == Some('/') {
            depth -= 1;
            out.push_str("  ");
            i += 2;
            if depth == 0 {
                return i;
            }
        } else {
            blank(out, ch[i]);
            i += 1;
        }
    }
    i
}

fn blank_string(ch: &[char], mut i: usize, out: &mut String) -> usize {
    out.push('"');
    i += 1;
    while i < ch.len() {
        match ch[i] {
            '\\' => {
                blank(out, ch[i]);
                i += 1;
                if i < ch.len() {
                    blank(out, ch[i]);
                    i += 1;
                }
            }
            '"' => {
                out.push('"');
                return i + 1;
            }
            c => {
                blank(out, c);
                i += 1;
            }
        }
    }
    i
}

/// `'x'` and `'\n'` are char literals (body blanked); `'a` is a lifetime or a label (kept).
fn char_or_lifetime(ch: &[char], i: usize, out: &mut String) -> usize {
    out.push('\'');
    if ch.get(i + 1) == Some(&'\\') {
        let mut j = i + 1;
        while j < ch.len() && ch[j] != '\'' {
            if ch[j] == '\\' && j + 1 < ch.len() {
                blank(out, ch[j]);
                j += 1;
            }
            blank(out, ch[j]);
            j += 1;
        }
        if j < ch.len() {
            out.push('\'');
            j += 1;
        }
        return j;
    }
    if i + 2 < ch.len() && ch[i + 2] == '\'' {
        blank(out, ch[i + 1]);
        out.push('\'');
        return i + 3;
    }
    i + 1
}

/// Number of `#` of a raw string starting at `i` (`r"`, `r#"`, `br"`, `cr"`), or None.
fn raw_string_hashes(ch: &[char], i: usize) -> Option<usize> {
    let starts_token = match i {
        0 => true,
        _ if !is_ident(ch[i - 1]) => true,
        1 => matches!(ch[0], 'b' | 'c'),
        _ => matches!(ch[i - 1], 'b' | 'c') && !is_ident(ch[i - 2]),
    };
    if !starts_token {
        return None;
    }
    let mut j = i + 1;
    while j < ch.len() && ch[j] == '#' {
        j += 1;
    }
    (ch.get(j) == Some(&'"')).then_some(j - i - 1)
}

fn blank_raw_string(ch: &[char], i: usize, out: &mut String) -> usize {
    let hashes = raw_string_hashes(ch, i).unwrap_or(0);
    out.push('r');
    out.extend(std::iter::repeat_n('#', hashes));
    out.push('"');
    let mut j = i + hashes + 2;
    while j < ch.len() {
        let closes = ch[j] == '"' && (1..=hashes).all(|k| ch.get(j + k) == Some(&'#'));
        if closes {
            out.push('"');
            out.extend(std::iter::repeat_n('#', hashes));
            return j + 1 + hashes;
        }
        blank(out, ch[j]);
        j += 1;
    }
    j
}
