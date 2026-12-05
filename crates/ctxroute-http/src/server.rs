//! The server half of the daemon's HTTP/1.1 (Node's `http.createServer` as the daemon uses it):
//! one request read from a kept-alive connection, its body bounded, the answer written with the
//! headers Node writes. Written here, zero external crate (decision D1).
//! WARNING: a head over MAX_HEAD_BYTES is answered `431` and a head that does not parse `400`,
//! both with `Connection: close`, exactly the bytes of the daemon's `clientError` handler.
//! WARNING: a body over the caller's bound is READ TO ITS END and dropped (`body: None`): the
//! connection stays in step, and the daemon answers it `{}` as Node's `readBody` does.
//! WARNING: no timer here: the caller owns the connection's idle bound (Node's keep-alive 5 s).

use std::io::{self, BufRead, Write};

/// Node's default `maxHeaderSize` (16 KiB): the request line and every header together.
pub const MAX_HEAD_BYTES: usize = 16 * 1024;
/// Node's default `server.keepAliveTimeout`, written in the `Keep-Alive` header.
pub const KEEP_ALIVE_TIMEOUT_S: u64 = 5;

/// One request: what the daemon reads of it.
#[derive(Debug, PartialEq)]
pub struct Request {
    pub method: String,
    pub url: String,
    /// `None` when the body passed the bound (or ended before its declared length).
    pub body: Option<Vec<u8>>,
    pub keep_alive: bool,
}

/// What reading the connection gave.
#[derive(Debug, PartialEq)]
pub enum Next {
    Request(Request),
    /// The client closed between two requests: the normal end of a kept-alive connection.
    Closed,
    /// A head that cannot be served: the status to answer (400, 431) before closing, and the
    /// opening line as received (the daemon recognises an HTTP/2 preface in it).
    Reject(u16, Vec<u8>),
}

fn read_line(r: &mut dyn BufRead, used: &mut usize) -> io::Result<Option<Vec<u8>>> {
    let mut line = Vec::new();
    let room = (MAX_HEAD_BYTES + 1).saturating_sub(*used);
    let n = io::Read::take(&mut *r, room as u64).read_until(b'\n', &mut line)?;
    *used += n;
    if n == 0 {
        return Ok(None);
    }
    if line.last() != Some(&b'\n') {
        // Either the head passed its bound or the stream ended inside a line.
        return Ok(Some(line));
    }
    line.pop();
    if line.last() == Some(&b'\r') {
        line.pop();
    }
    Ok(Some(line))
}

fn header(line: &[u8]) -> Option<(String, String)> {
    let colon = line.iter().position(|b| *b == b':')?;
    let name = std::str::from_utf8(&line[..colon]).ok()?;
    if name.is_empty() || name.bytes().any(|b| b <= b' ' || b >= 0x7f) {
        return None;
    }
    let value = String::from_utf8_lossy(&line[colon + 1..]).trim().to_string();
    Some((name.to_ascii_lowercase(), value))
}

/// Reads `want` bytes, keeping at most `max`; `Ok(false)` when the stream ended first.
fn read_exact_bounded(r: &mut dyn BufRead, want: u64, keep: &mut Option<Vec<u8>>, max: usize) -> io::Result<bool> {
    let mut left = want;
    while left > 0 {
        let chunk = r.fill_buf()?;
        if chunk.is_empty() {
            return Ok(false);
        }
        let n = (chunk.len() as u64).min(left) as usize;
        if let Some(body) = keep.as_mut() {
            if body.len() + n > max {
                *keep = None;
            } else {
                body.extend_from_slice(&chunk[..n]);
            }
        }
        r.consume(n);
        left -= n as u64;
    }
    Ok(true)
}

fn read_chunked(r: &mut dyn BufRead, keep: &mut Option<Vec<u8>>, max: usize) -> io::Result<Option<bool>> {
    loop {
        let mut used = 0;
        let Some(line) = read_line(r, &mut used)? else { return Ok(Some(false)) };
        let text = String::from_utf8_lossy(&line);
        let size_text = text.split(';').next().unwrap_or("").trim();
        let Ok(size) = u64::from_str_radix(size_text, 16) else { return Ok(None) };
        if size == 0 {
            // Trailers, then the empty line.
            loop {
                let mut used = 0;
                match read_line(r, &mut used)? {
                    None => return Ok(Some(false)),
                    Some(l) if l.is_empty() => return Ok(Some(true)),
                    Some(_) => {}
                }
            }
        }
        if !read_exact_bounded(r, size, keep, max)? {
            return Ok(Some(false));
        }
        let mut used = 0;
        match read_line(r, &mut used)? {
            Some(l) if l.is_empty() => {}
            Some(_) => return Ok(None),
            None => return Ok(Some(false)),
        }
    }
}

/// Reads the next request of a connection. `max_body` is the daemon's body bound.
pub fn read_request(r: &mut dyn BufRead, max_body: usize, sent_continue: &mut dyn FnMut() -> io::Result<()>) -> io::Result<Next> {
    let mut used = 0;
    // Empty lines before a request line are tolerated, as llhttp does.
    let start = loop {
        match read_line(r, &mut used)? {
            None => return Ok(Next::Closed),
            Some(l) if l.is_empty() => {}
            Some(l) => break l,
        }
    };
    let opening = start.clone();
    if used > MAX_HEAD_BYTES {
        return Ok(Next::Reject(431, opening));
    }
    let start = String::from_utf8_lossy(&start).into_owned();
    let parts: Vec<&str> = start.split(' ').collect();
    if parts.len() != 3 || !parts[2].starts_with("HTTP/1.") || parts[0].is_empty() || parts[1].is_empty() {
        return Ok(Next::Reject(400, opening));
    }
    let (method, url, version) = (parts[0].to_string(), parts[1].to_string(), parts[2]);
    let mut headers = Vec::new();
    loop {
        let Some(line) = read_line(r, &mut used)? else { return Ok(Next::Closed) };
        if used > MAX_HEAD_BYTES {
            return Ok(Next::Reject(431, opening));
        }
        if line.is_empty() {
            break;
        }
        let Some(h) = header(&line) else { return Ok(Next::Reject(400, opening)) };
        headers.push(h);
    }
    let get = |name: &str| headers.iter().find(|(k, _)| k == name).map(|(_, v)| v.as_str());
    let connection = get("connection").unwrap_or("").to_ascii_lowercase();
    let keep_alive = if version == "HTTP/1.0" { connection.contains("keep-alive") } else { !connection.contains("close") };
    if get("expect").is_some_and(|e| e.eq_ignore_ascii_case("100-continue")) {
        sent_continue()?;
    }
    let mut body = Some(Vec::new());
    let chunked = get("transfer-encoding").is_some_and(|t| t.to_ascii_lowercase().contains("chunked"));
    let complete = if chunked {
        match read_chunked(r, &mut body, max_body)? {
            Some(done) => done,
            None => return Ok(Next::Reject(400, opening)),
        }
    } else {
        match get("content-length") {
            None => true,
            Some(v) => match v.parse::<u64>() {
                Ok(n) => read_exact_bounded(r, n, &mut body, max_body)?,
                Err(_) => return Ok(Next::Reject(400, opening)),
            },
        }
    };
    Ok(Next::Request(Request { method, url, body: if complete { body } else { None }, keep_alive: keep_alive && complete }))
}

/// `Wed, 26 Nov 2026 10:00:00 GMT` (RFC 9110 IMF-fixdate) for milliseconds since the epoch.
pub fn http_date(ms: i64) -> String {
    const DAYS: [&str; 7] = ["Thu", "Fri", "Sat", "Sun", "Mon", "Tue", "Wed"];
    const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
    let secs = ms.div_euclid(1000);
    let days = secs.div_euclid(86_400);
    let rem = secs.rem_euclid(86_400);
    // Civil date from days since 1970-01-01 (H. Hinnant's algorithm).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!(
        "{}, {:02} {} {} {:02}:{:02}:{:02} GMT",
        DAYS[days.rem_euclid(7) as usize],
        day,
        MONTHS[(month - 1) as usize],
        year,
        rem / 3600,
        rem % 3600 / 60,
        rem % 60
    )
}

/// The answer, with the headers Node's `res.writeHead(200, {...}); res.end(payload)` writes.
pub fn response_bytes(payload: &[u8], keep_alive: bool, date: &str) -> Vec<u8> {
    let connection = if keep_alive { format!("Connection: keep-alive\r\nKeep-Alive: timeout={KEEP_ALIVE_TIMEOUT_S}\r\n") } else { "Connection: close\r\n".to_string() };
    let mut out = format!("HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nDate: {date}\r\n{connection}\r\n", payload.len()).into_bytes();
    out.extend_from_slice(payload);
    out
}

/// The `clientError` answer: `400 Bad Request` or `431 Request Header Fields Too Large`.
pub fn reject_bytes(status: u16) -> Vec<u8> {
    let text = if status == 431 { "431 Request Header Fields Too Large" } else { "400 Bad Request" };
    format!("HTTP/1.1 {text}\r\nConnection: close\r\n\r\n").into_bytes()
}

/// `HTTP/1.1 100 Continue`, sent before reading a body the client holds back.
pub const CONTINUE: &[u8] = b"HTTP/1.1 100 Continue\r\n\r\n";

/// Writes all bytes and flushes.
pub fn send(w: &mut dyn Write, bytes: &[u8]) -> io::Result<()> {
    w.write_all(bytes)?;
    w.flush()
}
