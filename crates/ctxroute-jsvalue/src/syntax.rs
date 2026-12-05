//! The message V8's `JSON.parse` throws for a text it refuses (`SyntaxError.message`), byte for
//! byte, so a journal line written by the Rust hooks equals Node's (decision D41).
//! The walk mirrors V8's JSON parser (`src/json/json-parser.cc`, V8 12, measured on Node 22):
//! - a refusal BOUND TO A PLACE names it: `... in JSON at position P (line L column C)`, P in
//!   UTF-16 code units; `\r\n` is one line break, a lone `\r` or `\n` is one too;
//! - an unexpected character at a VALUE's place, or inside a literal, is reported by its token:
//!   end of input, a number (`-`, a digit), a string (`"`), or any other character quoted with
//!   the source (whole under 21 units, else 10 units of context on each side, `...` where cut);
//! - the whole source `undefined`, `NaN`, `Infinity` or `[object Object]` is named whole.
//! WARNING: it runs only on a text the parser REFUSED; its own walk is iterative (an explicit
//! stack), so a deeply nested refusal cannot overflow the thread's stack.
//! WARNING: never shorten a template or a context width here: each one was measured on Node.

use crate::JsStr;

const LF: u16 = 0x0A;
const CR: u16 = 0x0D;
const CONTEXT: usize = 10;
const SHORT_SOURCE: usize = 2 * CONTEXT + 1;
const SPECIAL: [&str; 4] = ["[object Object]", "undefined", "Infinity", "NaN"];

const PROP_NAME_OR_RBRACE: &str = "Expected property name or '}' in JSON";
const COLON: &str = "Expected ':' after property name in JSON";
const COMMA_OR_RBRACE: &str = "Expected ',' or '}' after property value in JSON";
const COMMA_OR_RBRACK: &str = "Expected ',' or ']' after array element in JSON";
const DOUBLE_QUOTED: &str = "Expected double-quoted property name in JSON";
const UNTERMINATED: &str = "Unterminated string in JSON";
const BAD_CONTROL: &str = "Bad control character in string literal in JSON";
const BAD_ESCAPE: &str = "Bad escaped character in JSON";
const BAD_UNICODE: &str = "Bad Unicode escape in JSON";
const NO_NUMBER: &str = "No number after minus sign in JSON";
const NO_EXPONENT: &str = "Exponent part is missing a number in JSON";
const NO_FRACTION: &str = "Unterminated fractional number in JSON";
const TRAILING: &str = "Unexpected non-whitespace character after JSON";
const UNEXPECTED_NUMBER: &str = "Unexpected number in JSON";
const UNEXPECTED_STRING: &str = "Unexpected string in JSON";

/// Where the walk stopped: a refusal with its own words, or a token reported by its kind.
enum Fail {
    At(&'static str, usize),
    Token(usize),
}

#[derive(Clone, Copy)]
enum Frame {
    Object,
    Array,
}

struct Walk<'a> {
    u: &'a [u16],
    i: usize,
}

fn is_ws(c: u16) -> bool {
    matches!(c, 0x20 | 0x09 | LF | CR)
}

fn is_digit(c: u16) -> bool {
    (0x30..=0x39).contains(&c)
}

fn is_hex(c: u16) -> bool {
    is_digit(c) || (0x41..=0x46).contains(&c) || (0x61..=0x66).contains(&c)
}

impl Walk<'_> {
    fn at(&self, k: usize) -> Option<u16> {
        self.u.get(k).copied()
    }

    fn skip(&mut self) {
        while self.at(self.i).is_some_and(is_ws) {
            self.i += 1;
        }
    }

    /// A string from its opening quote, past its closing one.
    fn string(&mut self) -> Result<(), Fail> {
        self.i += 1;
        loop {
            let Some(c) = self.at(self.i) else { return Err(Fail::At(UNTERMINATED, self.i)) };
            match c {
                0x22 => {
                    self.i += 1;
                    return Ok(());
                }
                0x00..=0x1F => return Err(Fail::At(BAD_CONTROL, self.i)),
                0x5C => {
                    self.i += 1;
                    let Some(e) = self.at(self.i) else { return Err(Fail::Token(self.i)) };
                    if e > 0xFF {
                        return Err(Fail::Token(self.i));
                    }
                    match e {
                        0x22 | 0x5C | 0x2F | 0x62 | 0x66 | 0x6E | 0x72 | 0x74 => self.i += 1,
                        0x75 => {
                            for _ in 0..4 {
                                self.i += 1;
                                if !self.at(self.i).is_some_and(is_hex) {
                                    return Err(Fail::At(BAD_UNICODE, self.i));
                                }
                            }
                            self.i += 1;
                        }
                        _ => return Err(Fail::At(BAD_ESCAPE, self.i)),
                    }
                }
                _ => self.i += 1,
            }
        }
    }

    fn digits(&mut self) {
        while self.at(self.i).is_some_and(is_digit) {
            self.i += 1;
        }
    }

    fn number(&mut self) -> Result<(), Fail> {
        if self.at(self.i) == Some(0x2D) {
            self.i += 1;
        }
        match self.at(self.i) {
            Some(0x30) => {
                self.i += 1;
                if self.at(self.i).is_some_and(is_digit) {
                    return Err(Fail::Token(self.i));
                }
            }
            Some(c) if is_digit(c) => self.digits(),
            _ => return Err(Fail::At(NO_NUMBER, self.i)),
        }
        if self.at(self.i) == Some(0x2E) {
            self.i += 1;
            if !self.at(self.i).is_some_and(is_digit) {
                return Err(Fail::At(NO_FRACTION, self.i));
            }
            self.digits();
        }
        if matches!(self.at(self.i), Some(0x65 | 0x45)) {
            self.i += 1;
            if matches!(self.at(self.i), Some(0x2B | 0x2D)) {
                self.i += 1;
            }
            if !self.at(self.i).is_some_and(is_digit) {
                return Err(Fail::At(NO_EXPONENT, self.i));
            }
            self.digits();
        }
        Ok(())
    }

    /// V8's `ScanLiteral`: the first character already matched; a mismatch is reported at the
    /// character that differs, by its token; running out is the end of input.
    fn literal(&mut self, word: &str) -> Result<(), Fail> {
        let w: Vec<u16> = word.encode_utf16().collect();
        let remaining = self.u.len() - self.i;
        if remaining >= w.len() && self.u[self.i..self.i + w.len()] == w[..] {
            self.i += w.len();
            return Ok(());
        }
        self.i += 1;
        for expected in w.iter().skip(1).take(remaining - 1) {
            if self.u[self.i] != *expected {
                return Err(Fail::Token(self.i));
            }
            self.i += 1;
        }
        Err(Fail::Token(self.i))
    }

    /// `"name"` then `:`, the opening of a member.
    fn member_name(&mut self, refusal: &'static str) -> Result<(), Fail> {
        if self.at(self.i) != Some(0x22) {
            return Err(Fail::At(refusal, self.i));
        }
        self.string()?;
        self.skip();
        if self.at(self.i) != Some(0x3A) {
            return Err(Fail::At(COLON, self.i));
        }
        self.i += 1;
        Ok(())
    }

    /// One value at the cursor; `Ok(true)` when a container opened and its first member waits.
    fn value(&mut self, stack: &mut Vec<Frame>) -> Result<bool, Fail> {
        self.skip();
        let Some(c) = self.at(self.i) else { return Err(Fail::Token(self.i)) };
        match c {
            0x22 => self.string().map(|()| false),
            0x2D | 0x30..=0x39 => self.number().map(|()| false),
            0x74 => self.literal("true").map(|()| false),
            0x66 => self.literal("false").map(|()| false),
            0x6E => self.literal("null").map(|()| false),
            0x7B => {
                self.i += 1;
                self.skip();
                if self.at(self.i) == Some(0x7D) {
                    self.i += 1;
                    return Ok(false);
                }
                self.member_name(PROP_NAME_OR_RBRACE)?;
                stack.push(Frame::Object);
                Ok(true)
            }
            0x5B => {
                self.i += 1;
                self.skip();
                if self.at(self.i) == Some(0x5D) {
                    self.i += 1;
                    return Ok(false);
                }
                stack.push(Frame::Array);
                Ok(true)
            }
            _ => Err(Fail::Token(self.i)),
        }
    }

    /// Values until one is complete: an opened container expects its first value at once.
    fn values(&mut self, stack: &mut Vec<Frame>) -> Result<(), Fail> {
        while self.value(stack)? {}
        Ok(())
    }

    fn walk(&mut self) -> Result<(), Fail> {
        let mut stack = Vec::new();
        self.values(&mut stack)?;
        loop {
            let Some(&top) = stack.last() else {
                self.skip();
                return if self.i < self.u.len() { Err(Fail::At(TRAILING, self.i)) } else { Ok(()) };
            };
            self.skip();
            match (top, self.at(self.i)) {
                (Frame::Object, Some(0x2C)) => {
                    self.i += 1;
                    self.skip();
                    self.member_name(DOUBLE_QUOTED)?;
                    self.values(&mut stack)?;
                }
                (Frame::Array, Some(0x2C)) => {
                    self.i += 1;
                    self.values(&mut stack)?;
                }
                (Frame::Object, Some(0x7D)) | (Frame::Array, Some(0x5D)) => {
                    self.i += 1;
                    stack.pop();
                }
                (Frame::Object, _) => return Err(Fail::At(COMMA_OR_RBRACE, self.i)),
                (Frame::Array, _) => return Err(Fail::At(COMMA_OR_RBRACK, self.i)),
            }
        }
    }
}

/// ` (line L column C)` for a position, V8's `CalculateFileLocation`.
fn location(u: &[u16], pos: usize) -> String {
    let (mut line, mut last, mut k) = (1, 0, 0);
    while k < pos {
        if u[k] == CR && k + 1 < pos && u[k + 1] == LF {
            k += 1;
        }
        if u[k] == CR || u[k] == LF {
            line += 1;
            last = k + 1;
        }
        k += 1;
    }
    format!(" (line {line} column {})", 1 + pos - last)
}

fn placed(words: &str, u: &[u16], pos: usize) -> String {
    format!("{words} at position {pos}{}", location(u, pos))
}

fn lossy(u: &[u16]) -> String {
    JsStr::from_units(u.to_vec()).to_utf8_lossy()
}

/// A token reported by its kind (V8's `LookUpErrorMessageForJsonToken`).
fn token(u: &[u16], pos: usize) -> String {
    let n = u.len();
    let Some(&c) = u.get(pos) else { return "Unexpected end of JSON input".into() };
    if c == 0x22 {
        return placed(UNEXPECTED_STRING, u, pos);
    }
    if c == 0x2D || is_digit(c) {
        return placed(UNEXPECTED_NUMBER, u, pos);
    }
    let source = lossy(u);
    if SPECIAL.contains(&source.as_str()) {
        return format!("\"{source}\" is not valid JSON");
    }
    let ch = lossy(&u[pos..=pos]);
    if n < SHORT_SOURCE {
        return format!("Unexpected token '{ch}', \"{source}\" is not valid JSON");
    }
    if pos < CONTEXT {
        return format!("Unexpected token '{ch}', \"{}\"... is not valid JSON", lossy(&u[..pos + CONTEXT]));
    }
    if pos < n - CONTEXT {
        return format!("Unexpected token '{ch}', ...\"{}\"... is not valid JSON", lossy(&u[pos - CONTEXT..pos + CONTEXT]));
    }
    format!("Unexpected token '{ch}', ...\"{}\" is not valid JSON", lossy(&u[pos - CONTEXT..]))
}

/// The message `JSON.parse(text)` throws, or `None` when V8 accepts the text.
pub fn syntax_message(text: &JsStr) -> Option<String> {
    let u = text.units();
    let mut w = Walk { u, i: 0 };
    match w.walk() {
        Ok(()) => None,
        Err(Fail::At(words, pos)) => Some(placed(words, u, pos)),
        Err(Fail::Token(pos)) => Some(token(u, pos)),
    }
}
