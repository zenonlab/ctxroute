//! N frames per tool call: if one block cannot carry everything, segments are chunked to a
//! frame's capability (`CHUNK j/m` headers, cut at line ends, a monster line cut hard), packed
//! greedily into frames 1..N-1, and the last frame takes the largest prefix that still fits with
//! its DEFERRED notice; when nothing fits, ONE chunk goes out anyway (delivering beats describing).
//! WARNING: every frame of one call carries the SAME marker: never derive it per frame.

use crate::plan::{Plan, effective_budget, plan};
use crate::{MARKER_SIZE, Segment, announcement, body_of, largest_fit, cat, fingerprint, footer, header, num, s, separator};
use ctxroute_jsops::to_js_string;
use ctxroute_jsvalue::{JsStr, JsValue};

fn frame_header(marker: &JsStr, k: f64, n: f64) -> JsStr {
    cat(&[
        &s("\u{26a0}\u{fe0f} SEALED INJECTION \u{2014} FRAME "),
        &num(k),
        &s("/"),
        &num(n),
        &s(", end marked ###END:"),
        marker,
        &s("###\n   The "),
        &num(n),
        &s(" frames carry the SAME marker and arrive OUT OF ORDER: reassemble them by their number.\n   A missing number, or a missing marker = content truncated by the harness:\n   then read the files cited below yourself. Do not guess.\n\n"),
    ])
}

fn compose_frame(kept: &[Segment], remainder: &[Segment], k: f64, n: f64, marker: &JsStr, sealed: bool) -> JsStr {
    let body = body_of(kept);
    if !sealed {
        return cat(&[&body, &announcement(remainder)]);
    }
    let head = if n >= 2.0 { frame_header(marker, k, n) } else { header(marker) };
    cat(&[&head, &body, &announcement(remainder), &footer(marker)])
}

fn chunk_header(label: &JsValue, j: f64, m: f64) -> JsStr {
    cat(&[
        &s("\u{27e6} "),
        &to_js_string(label),
        &s(" \u{2014} CHUNK "),
        &num(j),
        &s("/"),
        &num(m),
        &s(" : reassemble the "),
        &num(m),
        &s(" chunks in order before reading \u{27e7}\n"),
    ])
}

/// Every segment longer than `capability` cut into headed chunks (`id#j/m`).
pub fn fragment(segments: &[Segment], capability: f64) -> Vec<Segment> {
    let mut chunks = Vec::new();
    for seg in segments {
        if (seg.text.len() as f64) <= capability {
            chunks.push(seg.clone());
            continue;
        }
        let header_width = chunk_header(&seg.label, 999.0, 999.0).len() as f64;
        let with_header = capability > header_width;
        let usable = if with_header { capability - header_width } else { capability.max(1.0) };
        let mut tranches: Vec<JsStr> = Vec::new();
        let mut current = JsStr::new();
        // `l.slice(0, usable)` then `l = l.slice(usable)`, walked by offset (O(line), never a
        // copy of the remainder per cut). WARNING (Node defect, D20): a usable width in (0, 1)
        // floors to 0 and both engines loop forever; only a fractional budget can produce it.
        let step = usable.floor().max(0.0) as usize;
        for line in seg.text.split(&s("\n")) {
            let mut start = 0usize;
            while ((line.len() - start) as f64) > usable {
                if !current.is_empty() {
                    tranches.push(std::mem::take(&mut current));
                }
                tranches.push(line.slice(start as i64, Some((start + step) as i64)));
                start += step;
            }
            let l = line.slice(start as i64, None);
            let candidate = if current.is_empty() { l.clone() } else { cat(&[&current, &s("\n"), &l]) };
            if (candidate.len() as f64) > usable {
                tranches.push(std::mem::replace(&mut current, l));
            } else {
                current = candidate;
            }
        }
        if !current.is_empty() {
            tranches.push(current);
        }
        let m = tranches.len() as f64;
        for (j, t) in tranches.into_iter().enumerate() {
            let j = (j + 1) as f64;
            let id = cat(&[&seg.id, &s("#"), &num(j), &s("/"), &num(m)]);
            let text = if with_header { cat(&[&chunk_header(&seg.label, j, m), &t]) } else { t };
            chunks.push(Segment { id, text, label: seg.label.clone(), label_first: true });
        }
    }
    chunks
}

/// What a sealed frame leaves for content: the budget minus the frame envelope (`n` frames).
pub fn frame_capacity(budget: f64, frames: f64) -> f64 {
    let n = if frames.fract() == 0.0 && frames.is_finite() { frames.max(2.0) } else { 2.0 };
    let m = s(&"0".repeat(MARKER_SIZE));
    effective_budget(budget) - (frame_header(&m, n, n).len() + footer(&m).len()) as f64
}

/// The single-block envelope (header + footer) length.
pub fn envelope_size() -> usize {
    let m = s(&"0".repeat(MARKER_SIZE));
    header(&m).len() + footer(&m).len()
}

/// Plan `frames` frames (`Number.isInteger(frames) && frames >= 2`, else one).
pub fn plan_frames(list: &[Segment], budget: f64, frames: f64) -> Vec<Plan> {
    let max = effective_budget(budget);
    let n = if frames.is_finite() && frames.fract() == 0.0 && frames >= 2.0 { frames } else { 1.0 };
    let count = n as usize;
    let solo = plan(list, max);
    if solo.deferred.is_empty() {
        return std::iter::once(solo).chain((1..count).map(|_| Plan::empty())).collect();
    }
    let marker = fingerprint(&cat(&[&JsStr::join(&list.iter().map(|x| x.text.clone()).collect::<Vec<_>>(), &separator()), &num(n)]));
    let capability = frame_capacity(max, n);
    let sealed = capability > 0.0;
    let mut rest: std::collections::VecDeque<Segment> = fragment(list, if sealed { capability } else { max }).into();
    // WARNING: fits are decided on LENGTHS (the frame envelope does not depend on the body), the
    // text is composed once per frame: composing every trial was quadratic in the chunk count.
    let envelope = |k: usize| compose_frame(&[], &[], k as f64, n, &marker, sealed).len();
    let mut groups: Vec<Vec<Segment>> = Vec::new();
    for i in 0..count - 1 {
        let mut kept: Vec<Segment> = Vec::new();
        let (base, mut body) = (envelope(i + 1), 0usize);
        while let Some(next) = rest.front() {
            let grown = body + next.text.len() + if kept.is_empty() { 0 } else { separator().len() };
            if ((base + grown) as f64) > max {
                break;
            }
            body = grown;
            kept.extend(rest.pop_front());
        }
        groups.push(kept);
    }
    let rest: Vec<Segment> = rest.into();
    let (last, final_deferred, cites) = match largest_fit(&rest, envelope(count), max) {
        Some(k) => (rest[..k].to_vec(), rest[k..].to_vec(), rest[k..].to_vec()),
        // Nothing fits: ONE chunk goes out anyway, the rest waits uncited.
        None if !rest.is_empty() => (vec![rest[0].clone()], rest[1..].to_vec(), Vec::new()),
        None => (Vec::new(), Vec::new(), Vec::new()),
    };
    groups.push(last);
    groups
        .into_iter()
        .enumerate()
        .map(|(i, kept)| {
            let is_last = i == count - 1;
            if kept.is_empty() {
                return Plan::empty();
            }
            let cite: &[Segment] = if is_last { &cites } else { &[] };
            Plan {
                text: compose_frame(&kept, cite, (i + 1) as f64, n, &marker, sealed),
                emitted: kept.iter().map(|x| x.id.clone()).collect(),
                deferred: if is_last { final_deferred.clone() } else { Vec::new() },
                segments: kept,
                marker: if sealed { marker.clone() } else { JsStr::new() },
            }
        })
        .collect()
}
