//! One POST and its answer over a connected stream (the wire of `state-client.js`): the request
//! carries `content-type: application/json` and an exact `content-length`; the answer's body is
//! framed by `content-length`, by `transfer-encoding: chunked`, or by the end of the stream.
//! WARNING: an answer that stops before its declared end is an ERROR (ECONNRESET, as Node's
//! `aborted`), never a shorter body: a cut JSON parsed as complete would be a silent lie.
//! WARNING: bounded reads: 64 KiB of head, 64 MiB of body (the largest answer the framework
//! composes is a mod's 100,000 characters); past a bound the answer is an error, not a cut.

use std::io::{self, Read};

pub const MAX_HEAD: usize = 64 * 1024;
pub const MAX_BODY: usize = 64 * 1024 * 1024;

/// What came back: the status and the raw body bytes.
#[derive(Debug, PartialEq, Eq)]
pub struct Answer {
    pub status: u16,
    pub body: Vec<u8>,
}

fn reset(why: &str) -> io::Error {
    io::Error::new(io::ErrorKind::ConnectionReset, why.to_string())
}

/// The request bytes, Node's header order for `http.request` with these two headers.
pub fn request_bytes(route: &str, body: &[u8]) -> Vec<u8> {
    let head = format!("POST {route} HTTP/1.1\r\ncontent-type: application/json\r\ncontent-length: {}\r\nHost: localhost\r\nConnection: close\r\n\r\n", body.len());
    let mut out = head.into_bytes();
    out.extend_from_slice(body);
    out
}

/// Sends one POST and reads its whole answer.
pub fn post(stream: &mut dyn super::transport::Stream, route: &str, body: &[u8]) -> io::Result<Answer> {
    stream.write_all(&request_bytes(route, body))?;
    stream.flush()?;
    read_answer(stream)
}

struct Reader<'a> {
    stream: &'a mut dyn Read,
    buf: Vec<u8>,
    at: usize,
    eof: bool,
}

impl Reader<'_> {
    fn fill(&mut self) -> io::Result<bool> {
        if self.eof {
            return Ok(false);
        }
        let mut chunk = [0u8; 8192];
        let n = loop {
            match self.stream.read(&mut chunk) {
                Ok(n) => break n,
                Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
                // A Windows pipe whose server closed reads as BrokenPipe: that is the end.
                Err(e) if e.kind() == io::ErrorKind::BrokenPipe => break 0,
                Err(e) => return Err(e),
            }
        };
        if n == 0 {
            self.eof = true;
            return Ok(false);
        }
        self.buf.extend_from_slice(&chunk[..n]);
        Ok(true)
    }

    /// One line ending in CRLF, without it.
    fn line(&mut self, bound: usize) -> io::Result<Vec<u8>> {
        loop {
            if let Some(i) = self.buf[self.at..].windows(2).position(|w| w == b"\r\n") {
                let line = self.buf[self.at..self.at + i].to_vec();
                self.at += i + 2;
                return Ok(line);
            }
            if self.buf.len() - self.at > bound {
                return Err(reset("answer line past its bound"));
            }
            if !self.fill()? {
                return Err(reset("answer cut before the end of a line"));
            }
        }
    }

    fn take(&mut self, n: usize) -> io::Result<Vec<u8>> {
        while self.buf.len() - self.at < n {
            if !self.fill()? {
                return Err(reset("answer cut before its declared end"));
            }
        }
        let out = self.buf[self.at..self.at + n].to_vec();
        self.at += n;
        Ok(out)
    }

    fn rest(&mut self) -> io::Result<Vec<u8>> {
        while self.fill()? {
            if self.buf.len() - self.at > MAX_BODY {
                return Err(reset("answer body past its bound"));
            }
        }
        Ok(self.buf[self.at..].to_vec())
    }
}

fn hex(line: &[u8]) -> io::Result<usize> {
    let digits = line.split(|&b| b == b';').next().unwrap_or_default();
    let text = std::str::from_utf8(digits).map_err(|_| reset("chunk size is not text"))?.trim();
    usize::from_str_radix(text, 16).map_err(|_| reset("chunk size is not hexadecimal"))
}

/// Reads a status line, the headers and the body.
pub fn read_answer(stream: &mut dyn Read) -> io::Result<Answer> {
    let mut r = Reader { stream, buf: Vec::new(), at: 0, eof: false };
    let status_line = r.line(MAX_HEAD)?;
    let status = std::str::from_utf8(&status_line).ok().and_then(|l| l.split(' ').nth(1)).and_then(|s| s.parse::<u16>().ok()).ok_or_else(|| reset("no HTTP status line"))?;
    let (mut length, mut chunked, mut head) = (None, false, status_line.len());
    loop {
        let line = r.line(MAX_HEAD)?;
        head += line.len() + 2;
        if head > MAX_HEAD {
            return Err(reset("answer head past its bound"));
        }
        if line.is_empty() {
            break;
        }
        let text = String::from_utf8_lossy(&line);
        let Some((name, value)) = text.split_once(':') else { continue };
        match name.trim().to_ascii_lowercase().as_str() {
            "content-length" => length = Some(value.trim().parse::<usize>().map_err(|_| reset("content-length is not a number"))?),
            "transfer-encoding" => chunked = value.trim().eq_ignore_ascii_case("chunked"),
            _ => {}
        }
    }
    let body = if chunked {
        let mut body = Vec::new();
        loop {
            let size = hex(&r.line(MAX_HEAD)?)?;
            if size == 0 {
                // Trailers, then the empty line.
                while !r.line(MAX_HEAD)?.is_empty() {}
                break;
            }
            if body.len() + size > MAX_BODY {
                return Err(reset("answer body past its bound"));
            }
            body.extend(r.take(size)?);
            if !r.line(MAX_HEAD)?.is_empty() {
                return Err(reset("chunk not followed by its CRLF"));
            }
        }
        body
    } else if let Some(n) = length {
        if n > MAX_BODY {
            return Err(reset("answer body past its bound"));
        }
        r.take(n)?
    } else {
        r.rest()?
    };
    Ok(Answer { status, body })
}
