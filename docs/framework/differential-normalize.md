---
match: differential-normalize
mode: smart
threshold: 34
---
# differential-normalize.js — the reader that could make the differentials BLIND (1/3)
⚠️ **SINGLE SOURCE of the 2 differentials** (`pretool-differential`, `mcp-differential`). Never a copy inside a suite: two normalizations diverge, and two nets that no longer filter the same thing no longer prove anything together. That is why the local `unseal()` of `pretool-differential` was DELETED on 2026-08-21 — a second reader of one envelope.
🛑 **IT REMOVES MATERIAL BEFORE COMPARISON** — legitimate (the `protect-files.js` oracle has been FROZEN since July and ignores everything born after: seal, ordinal, frames, chunks), but it demands its negative-check. An UNTESTED comparison filter can swallow a REAL regression, and both nets would stay GREEN on it.
🛑 **ANCHORED ON THE SOURCE TAG, NEVER A BLIND ERASURE**: removing every `[DOC x/y]` wherever it appears would swallow a doc whose BODY contains that text — the differentials would go one-eyed exactly where we thought we were strengthening them. Part ③ of the negative-check.
✅ **EQUALITY GIVEN BACK (2026-08-21) — `reassemble(frames)`, no more prefix.** A doc grown past one frame (~7,661 c) is CHUNKED while the frozen oracle returns it WHOLE. The first answer compared chunk 1 as a PREFIX and a divergence past it was INVISIBLE; the caller now DRIVES the frames the action declares and this module glues them back **by the protocol's own fields** (RFC 2046 `message/partial` + RFC 6455: `FRAME k/N`, `CHUNK j/m`, shared end marker), then the whole document is compared for EQUALITY. 🛑 NEVER "fix" a red by SHORTENING a doc — that degrades a deliverable to fit OUR plumbing.
More of this doc arrives when a gesture names its subject: `differential-normalize-part2.md` to `differential-normalize-part3.md`.
