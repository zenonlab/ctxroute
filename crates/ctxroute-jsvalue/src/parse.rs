//! `JSON.parse(text)` without reviver. Iterative (an explicit stack, never recursion), so a
//! deeply nested input cannot overflow the thread stack. Strict JSON grammar: whitespace is
//! space, tab, LF, CR only; `\uXXXX` may produce lone surrogates, kept as they are.
//! WARNING: duplicate keys follow JS: the LAST value wins, at the FIRST key's position.

use crate::{JsObject, JsStr, JsValue};

/// A refusal with the code-unit position where the text stopped being JSON.
#[derive(Debug, Clone, PartialEq)]
pub struct ParseError {
    pub position: usize,
    pub reason: &'static str,
}

enum Frame {
    Array(Vec<JsValue>),
    Object(JsObject, Option<JsStr>),
}

struct Cursor<'a> {
    u: &'a [u16],
    i: usize,
}

impl Cursor<'_> {
    fn err<T>(&self, reason: &'static str) -> Result<T, ParseError> {
        Err(ParseError { position: self.i, reason })
    }

    fn skip_ws(&mut self) {
        while self.i < self.u.len() && matches!(self.u[self.i], 0x20 | 0x09 | 0x0A | 0x0D) {
            self.i += 1;
        }
    }

    fn peek(&self) -> Option<u16> {
        self.u.get(self.i).copied()
    }

    fn eat(&mut self, c: u8) -> bool {
        let hit = self.peek() == Some(u16::from(c));
        self.i += usize::from(hit);
        hit
    }

    fn literal(&mut self, word: &str, value: JsValue) -> Result<JsValue, ParseError> {
        for b in word.bytes() {
            if !self.eat(b) {
                return self.err("unexpected token");
            }
        }
        Ok(value)
    }

    fn string(&mut self) -> Result<JsStr, ParseError> {
        self.i += 1;
        let mut out = Vec::new();
        loop {
            let Some(c) = self.peek() else { return self.err("unterminated string") };
            self.i += 1;
            match c {
                0x22 => return Ok(JsStr::from_units(out)),
                0x00..=0x1F => {
                    self.i -= 1;
                    return self.err("bad control character in string");
                }
                0x5C => {
                    let Some(e) = self.peek() else { return self.err("unterminated string") };
                    self.i += 1;
                    out.push(match e {
                        0x22 | 0x5C | 0x2F => e,
                        0x62 => 0x08,
                        0x66 => 0x0C,
                        0x6E => 0x0A,
                        0x72 => 0x0D,
                        0x74 => 0x09,
                        0x75 => self.hex4()?,
                        _ => {
                            self.i -= 1;
                            return self.err("bad escaped character");
                        }
                    });
                }
                _ => out.push(c),
            }
        }
    }

    fn hex4(&mut self) -> Result<u16, ParseError> {
        let mut v = 0u16;
        for _ in 0..4 {
            let d = self.peek().and_then(|c| char::from_u32(u32::from(c))).and_then(|c| c.to_digit(16));
            let Some(d) = d else { return self.err("bad unicode escape") };
            v = v * 16 + d as u16;
            self.i += 1;
        }
        Ok(v)
    }

    fn number(&mut self) -> Result<JsValue, ParseError> {
        let start = self.i;
        self.eat(b'-');
        let digit = |c: Option<u16>| c.is_some_and(|c| (0x30..=0x39).contains(&c));
        if self.eat(b'0') {
        } else if digit(self.peek()) {
            while digit(self.peek()) {
                self.i += 1;
            }
        } else {
            return self.err("no number after minus sign");
        }
        if self.eat(b'.') {
            if !digit(self.peek()) {
                return self.err("unterminated fractional number");
            }
            while digit(self.peek()) {
                self.i += 1;
            }
        }
        if self.eat(b'e') || self.eat(b'E') {
            let _ = self.eat(b'+') || self.eat(b'-');
            if !digit(self.peek()) {
                return self.err("exponent part is missing a number");
            }
            while digit(self.peek()) {
                self.i += 1;
            }
        }
        let text: String = self.u[start..self.i].iter().map(|c| *c as u8 as char).collect();
        Ok(JsValue::Number(text.parse::<f64>().unwrap_or(f64::NAN)))
    }

    /// A scalar, or None after pushing a new container frame.
    fn value(&mut self, stack: &mut Vec<Frame>) -> Result<Option<JsValue>, ParseError> {
        self.skip_ws();
        Ok(Some(match self.peek() {
            Some(0x7B) => {
                self.i += 1;
                stack.push(Frame::Object(JsObject::new(), None));
                return Ok(None);
            }
            Some(0x5B) => {
                self.i += 1;
                stack.push(Frame::Array(Vec::new()));
                return Ok(None);
            }
            Some(0x22) => JsValue::String(self.string()?),
            Some(0x74) => self.literal("true", JsValue::Bool(true))?,
            Some(0x66) => self.literal("false", JsValue::Bool(false))?,
            Some(0x6E) => self.literal("null", JsValue::Null)?,
            Some(c) if c == 0x2D || (0x30..=0x39).contains(&c) => self.number()?,
            Some(_) => return self.err("unexpected token"),
            None => return self.err("unexpected end of JSON input"),
        }))
    }
}

/// `JSON.parse(text)`.
pub fn parse(text: &JsStr) -> Result<JsValue, ParseError> {
    let mut c = Cursor { u: text.units(), i: 0 };
    let mut stack: Vec<Frame> = Vec::new();
    let mut done = c.value(&mut stack)?;
    loop {
        // Open a member slot of the innermost container, or close it.
        if done.is_none() {
            c.skip_ws();
            match stack.last_mut() {
                None => return c.err("internal: no open container"),
                Some(Frame::Array(items)) => {
                    if items.is_empty() && c.eat(b']') {
                        done = stack.pop().map(|f| match f {
                            Frame::Array(a) => JsValue::Array(a),
                            Frame::Object(o, _) => JsValue::Object(o),
                        });
                    } else {
                        done = c.value(&mut stack)?;
                        continue;
                    }
                }
                Some(Frame::Object(obj, key)) => {
                    if obj.is_empty() && key.is_none() && c.eat(b'}') {
                        done = stack.pop().map(|f| match f {
                            Frame::Object(o, _) => JsValue::Object(o),
                            Frame::Array(a) => JsValue::Array(a),
                        });
                    } else {
                        if c.peek() != Some(0x22) {
                            return c.err("expected property name");
                        }
                        *key = Some(c.string()?);
                        c.skip_ws();
                        if !c.eat(b':') {
                            return c.err("expected colon after property name");
                        }
                        done = c.value(&mut stack)?;
                        continue;
                    }
                }
            }
        }
        let Some(value) = done.take() else { continue };
        // Attach the finished value to its parent, then expect a separator or a close.
        let Some(parent) = stack.last_mut() else {
            c.skip_ws();
            return if c.i == c.u.len() { Ok(value) } else { c.err("unexpected non-whitespace after JSON") };
        };
        let close = match parent {
            Frame::Array(items) => {
                items.push(value);
                b']'
            }
            Frame::Object(obj, key) => {
                obj.insert(key.take().unwrap_or_default(), value);
                b'}'
            }
        };
        c.skip_ws();
        if c.eat(b',') {
            c.skip_ws();
            if let Some(Frame::Object(_, _)) = stack.last() {
                if c.peek() != Some(0x22) {
                    return c.err("expected property name after comma");
                }
                if let Some(Frame::Object(_, key)) = stack.last_mut() {
                    *key = Some(c.string()?);
                }
                c.skip_ws();
                if !c.eat(b':') {
                    return c.err("expected colon after property name");
                }
            }
            done = c.value(&mut stack)?;
        } else if c.eat(close) {
            done = stack.pop().map(|f| match f {
                Frame::Array(a) => JsValue::Array(a),
                Frame::Object(o, _) => JsValue::Object(o),
            });
        } else {
            return c.err("expected comma or closing bracket");
        }
    }
}
