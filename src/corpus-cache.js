// ═══════════════════════════════════════════════════════════════════════
// CORPUS CACHE — resident CORPUS ROOTS and resident SINGLE FILES, both
// dropped by the KERNEL. ONE mechanism, two KINDS of entry.
// ═══════════════════════════════════════════════════════════════════════
//
// 🛑 WHY THE SKILL BODIES LIVE HERE AND NOT IN A CACHE OF THEIR OWN. Until
//    2026-08-21 this file's last line DECLARED the gap: `skillAdapter` read
//    `paths.skillsDir()/{name}.md` with a bare `fs.readFileSync`, so a 90–120 KB
//    skill body was re-read on every request the daemon served. Closing it had
//    exactly two shapes, and only one of them is admissible here:
//    ① route the skill read through `readCorpus` — REFUSED, and the reason is
//       measured, not aesthetic: `readCorpus` walks a whole ROOT, and the skills
//       root is the harness's `~/.claude/commands/` with ~45 skills of ~120 KB.
//       Every spawned hook — production TODAY — would read ~5 MB to obtain the
//       ONE body it matched. A residency change must never make the UNCACHED
//       path heavier; that path is the one the whole fleet still runs on.
//    ② hold single files, keyed by their path, in THIS module — chosen.
//    🛑 AND IT IS NOT A SECOND CACHE. One Map, one `drop`, one `armWatchers`,
//       one `closeEntry`, one `invalidateAll`, one fail-open policy, one
//       read-through-past-the-ceiling policy. What differs is the SHAPE of what
//       an entry holds (an array of documents · one string) and WHICH ceiling
//       bounds it, because a root and a file bound two different resources. Two
//       MECHANISMS would drift — this repository has paid that bill on two
//       normalisations, two cascades and two resolutions. Two KINDS under one
//       mechanism cannot drift: they share every line that decides anything.
//
// ═══════════════════════════════════════════════════════════════════════
//
// 📐 WHY IT EXISTS, MEASURED 2026-08-20 AND IT MOVES THE TARGET. A round trip
//    through the daemon costs **41.49 ms**, of which the **transport is 0.17 ms**.
//    The other 41 ms are the CORPUS RE-READ — the very cost the spawn lane pays
//    too, hidden inside node's startup. The daemon alone takes an action from
//    ~5.3 s to ~660 ms; the REST of the win is here, and nowhere near the pipe.
//    🛑 Do not "optimise the pipe": it has already been measured and it is 0.4 %.
//
// 🛑 OFF BY DEFAULT, AND THAT IS THE PARITY GUARANTEE. `corpus.js` consults this
//    module only after an explicit `enableCache()`. A spawned hook, a lint, a
//    test, `explain.js` — none of them enable it, so they walk the filesystem
//    exactly as before, byte for byte. Only a LONG-LIVED process may hold a
//    snapshot, because only a long-lived process can be told when it goes stale.
//
// 🛑 INVALIDATION IS AN EVENT, NEVER A DELAY. The kernel already knows when a
//    file changed (inotify · ReadDirectoryChangesW · FSEvents) and `fs.watch` is
//    the interface to it. There is NO timer, NO TTL, NO poll and NO mtime
//    comparison anywhere in this file: a temporal call would have to be declared
//    to the budget, whose only two admissible motives are `distant` and
//    `undecidable`, and neither describes a file on this machine. If you find
//    yourself reaching for a delay here, the design is wrong.
//
// 🛑 WE WATCH DIRECTORIES, NOT FILES, AND IT IS MEASURED. Git does not write a
//    file in place: it writes a temporary file and RENAMES it over the target. A
//    watch on the file follows the dead inode and goes SILENTLY DEAF — strictly
//    worse than no watch at all, because a deaf watcher is indistinguishable
//    from a quiet one. Every directory the read WALKED is watched, so a file
//    created, renamed over, or deleted anywhere in the corpus fires an event.
//    ⚠️ A directory created LATER is covered too: creating it is itself an event
//    in its parent, which drops the entry; the next read re-walks and re-watches.
//
// ⚠️ AN EVENT DROPS, IT NEVER EXITS. `watchOwnCode` kills the process when the
//    CODE moves, because serving stale logic is a green that lies. A DOC moving
//    is the normal working day of this fleet — dropping the snapshot is the whole
//    response, and the next request rebuilds it from disk.
//
// ⚠️ FAIL-OPEN, PER ROOT. If a watch cannot be established the snapshot is NOT
//    kept: we hand back the freshly read corpus and stay on the re-read-every-time
//    behaviour for that root. **We never serve what we cannot be told about.**
//    One blind directory costs performance; a stale corpus costs correctness.
// ═══════════════════════════════════════════════════════════════════════

'use strict';

// 🛑 A CEILING IN THE SAME GESTURE AS THE WRITER — the space doctrine, applied to
//    RAM, exactly as `memory-store-pure.js` applies it to the state. A daemon runs
//    for WEEKS; a cache without a bound is not "a big number", it is a DATED
//    outage. The arithmetic is written in the open so the next reader can refute
//    it rather than trust it.
//
// 📐 WHAT ONE ENTRY HOLDS: exactly ONE snapshot of ONE corpus root — the same
//    bytes the daemon reads on EVERY request today. The change is residency, not
//    volume: what was transient becomes held. Fleet measured at ~386 documents
//    written to a "< 10 lines" convention; at a generous 10 KB each that is
//    ~4 MB per root, and the SESSION and MCP roots are far smaller.
//
// 📐 WHY THE ENTRY COUNT IS BOUNDED BY CONSTRUCTION AND WHY THAT IS NOT ENOUGH.
//    The keys are `(directory, prefix)` pairs, and the callers use exactly three,
//    all named in `paths.js`: the fleet docs, `docs/mcp/`, `docs/session/`. But a
//    bound that rests on "the callers currently pass three values" is a bound held
//    OUTSIDE the code that must respect it — the class of defect this repository
//    exists to remove. So the count is CAPPED here, and the cap is the eviction:
//    past it we simply stop caching and read through. Ceiling = 8 roots × one
//    corpus each ⇒ a few MB, and it cannot grow with uptime, traffic or sessions.
// ⚠️ EVICTION IS BY EVENT, NOT BY AGE OR SIZE — there is nothing to expire. An
//    entry lives until the kernel says its content changed. No clock is consulted.
// ⚠️ READ THROUGH RATHER THAN EVICT A NEIGHBOUR: an LRU here would let a fourth
//    root silently destroy the caching of the three that matter on every request
//    (thrashing), which reads as "the cache does nothing" with no way to see why.
//    Refusing to cache the surplus is slower for the surplus and honest for the rest.
const MAX_ROOTS = 8;

// 📐 THE FILE CEILING, AND HERE IT ACTUALLY BITES — the arithmetic in the open so
//    the next reader can refute it rather than trust it.
//    WHAT ONE FILE ENTRY HOLDS: one skill BODY, measured on this fleet at **90 to
//    120 KB**, and the fleet declares **~45 skills**. Everything resident would be
//    45 × 120 KB ≈ **5.4 MB of characters**, i.e. up to ~10.8 MB of RAM (a V8 string
//    costs up to 2 bytes per character). Unbounded, that is not "a big number", it
//    is a DATED outage on a daemon that runs for weeks.
//    ⇒ TWO BOUNDS, because one alone is refutable:
//    ① COUNT: 16 files. A request matches ZERO or ONE skill (measured usage), so 16
//       is already several sessions' worth of distinct perimeters — 16 × 120 KB ≈
//       1.9 MB of characters, ~3.8 MB of RAM. It cannot grow with uptime, traffic or
//       sessions: the key is a PATH, never a session.
//    ② CHARACTERS: 4,194,304 resident characters ⇒ ~8 MB of RAM at the worst case
//       above. The count alone would be defeated by ONE pathological file; the
//       characters alone would let thousands of tiny files pile up watchers.
// ⚠️ EVICTION IS BY EVENT, NOT BY AGE OR SIZE — there is nothing to expire, exactly
//    as for the roots. A bound is reached ⇒ we READ THROUGH, we never evict a
//    neighbour: an LRU would let the 17th skill destroy the residency of the 16 that
//    matter, on every request, which reads as "the cache does nothing" with nothing
//    to see. Slower for the surplus, honest for the rest.
const MAX_FILES = 16;
// ⚠️ WRITTEN AS ITS VALUE, NEVER `4 * 1024 * 1024`. A module-level expression is
//    evaluated at LOAD time, i.e. inside no test callback, so every mutant of it is
//    covered by nothing and survives BY CONSTRUCTION (measured 2026-08-21: two
//    survivors here, killable by no cell). The arithmetic that justifies the number
//    is spelled out immediately above, where a reader can refute it.
const MAX_FILE_CHARS = 4194304;

/**
 * The key of one corpus root.
 * ⚠️ The separator is a NUL, because no path and no prefix may contain one: with a
 *    plain space, `dir="a b"`+`prefix="c/"` and `dir="a"`+`prefix="b c/"` collide,
 *    and a collision here serves one corpus under another corpus's name.
 * ⚠️ `String.fromCharCode(0)` and never a quoted escape: a NUL typed inside a
 *    string literal is INVISIBLE in every editor and every diff, so the next
 *    reader sees two adjacent quotes and "fixes" the separator away.
 */
function rootKey(dir, prefix) {
  return String(dir) + String.fromCharCode(0) + String(prefix);
}

/**
 * The key of one resident FILE, in the SAME map as the roots.
 * ⚠️ TWO adjacent NULs, and that is what makes the two kinds unable to collide BY
 *    CONSTRUCTION rather than by convention: `rootKey` emits exactly ONE NUL (a
 *    path cannot contain one, and neither can a prefix), so the string
 *    `NUL NUL <path>` is unreachable from it whatever a caller passes. A shared
 *    map with a colliding key would serve a skill body where a corpus is expected.
 * ⚠️ `String.fromCharCode(0)` and never a quoted escape — same reason as above: a
 *    NUL typed inside a literal is INVISIBLE in every editor and every diff.
 */
function fileKey(file) {
  const nul = String.fromCharCode(0);
  return nul + nul + String(file);
}

/**
 * Closes the watchers of ONE entry.
 * ⚠️ A FUNCTION AND NOT AN INNER LOOP, deliberately: `drop`, `invalidateAll` and
 *    the failure path of `armWatchers` all need it, and writing it inline in each
 *    would nest one traversal inside another — which `no-undeclared-quadratic`
 *    counts, rightly, and which nothing here needs.
 * ⚠️ Closing twice is normal (an event and a shutdown can race in the same tick)
 *    and must be harmless, hence the swallow. 🛑 THE SWALLOW IS THE WHOLE
 *    PROTECTION — there is deliberately NO `entry.watchers = []` reset afterwards:
 *    `drop` removes the entry from the map BEFORE closing it and `invalidateAll`
 *    goes through `drop`, so no path can reach the same entry twice. The reset
 *    therefore changed nothing any caller could observe (a mutation survivor with
 *    nothing to kill it) while reading as if it were the guarantee. It is not.
 * @param {{watchers: Array<{close: () => void}>}} entry
 */
function closeEntry(entry) {
  for (const w of entry.watchers) {
    try { w.close(); } catch { /* already closed — the desired end state */ }
  }
}

/**
 * A snapshot handed to a caller is always a FRESH array of FRESH objects.
 *
 * 🛑 THIS IS WHAT KEEPS THE DIFFERENTIAL BYTE-IDENTICAL, and it is not paranoia.
 *    Without the cache each consumer received an array nobody else could see; with
 *    it, one consumer mutating `d.text` (or splicing the array) would poison every
 *    later request — a corruption that appears only on the SECOND call, i.e. never
 *    in a test that makes one. Copying costs no I/O and no parsing; the strings
 *    themselves are shared, and strings are immutable.
 * @param {Array<{doc: string, text: string}>} snapshot
 * @returns {Array<{doc: string, text: string}>}
 */
function handOut(snapshot) {
  return snapshot.map((e) => ({ doc: e.doc, text: e.text }));
}

/**
 * Builds a cache over a corpus reader.
 *
 * @param {{
 *   read: (dir: string, prefix: string, dirsOut: string[]) => Array<{doc: string, text: string}>,
 *   readOne: (file: string, dirsOut: string[]) => string,
 *   watch: (dir: string, cb: () => void) => {close: () => void},
 *   maxRoots?: number,
 *   maxFiles?: number,
 *   maxFileChars?: number
 * }} deps `read` walks the filesystem and reports the directories it entered;
 *   `readOne` reads ONE file and reports the directory that must be watched for it
 *   — ⚠️ the DIRECTORY, never the file, and that set is DERIVED from the read
 *   exactly as `dirsOut` is, for the same reason: an editor or a git checkout
 *   renames over its target, so a file watch follows the dead inode and goes
 *   SILENTLY deaf, which is strictly worse than no watch at all;
 *   `watch` is the kernel notification, injected so a test drives it without
 *   racing a real filesystem.
 * @returns {{
 *   read: (dir: string, prefix: string) => Array<{doc: string, text: string}>,
 *   derive: (dir: string, prefix: string, name: string, fn: (corpus: Array<{doc: string, text: string}>) => any) => any,
 *   readFile: (file: string) => string,
 *   invalidateAll: () => void,
 *   size: () => number,
 *   fileCount: () => number,
 *   watcherCount: () => number
 * }}
 */
function createCorpusCache(deps) {
  const { read, readOne, watch } = deps;
  // ⚠️ A CEILING IS A POSITIVE NUMBER, OR IT IS ABSENT — there is no third case, and
  //    the guard is deliberately NOT `typeof deps.maxRoots === 'number' && …`. The
  //    ONLY caller is `corpus.enableCache`, which forwards its optional arguments
  //    untouched or `undefined`; `undefined > 0` is already false, so the `typeof`
  //    half decided nothing for any REACHABLE input — three guards' worth of code
  //    that only froze itself (12 mutation survivors, killable by no honest cell).
  //    🛑 Re-adding it would mean the caller's contract changed: fix the CALLER.
  // ⚠️ A zero or negative ceiling is an ABSENCE, never "hold nothing": a caller that
  //    wants the ceiling to bite passes 1 and fills it.
  const maxRoots = deps.maxRoots > 0 ? deps.maxRoots : MAX_ROOTS;
  const maxFiles = deps.maxFiles > 0 ? deps.maxFiles : MAX_FILES;
  const maxFileChars = deps.maxFileChars > 0 ? deps.maxFileChars : MAX_FILE_CHARS;
  /**
   * ONE map, TWO kinds. `kind` is what a `drop` needs in order to give the right
   * ledger its allowance back — never to decide anything else.
   * ⚠️ ONLY THE FILE KIND NAMES ITSELF, and that asymmetry is measured, not sloppy:
   *    a root entry carrying `kind: 'root'` had NO reader (the single test is
   *    `=== 'file'`), so any value at all behaved identically — dead data that reads
   *    like a decision. The day a THIRD kind exists this equality becomes a switch
   *    and every kind names itself again.
   * @type {Map<string, {kind?: string, snapshot?: Array<{doc: string, text: string}>, text?: string, derived?: Map<string, any>, watchers: Array<{close: () => void}>}>}
   */
  const entries = new Map();
  // ⚠️ EXACT COUNTERS, NEVER A TRAVERSAL OF THE MAP. Counting the entries of one
  //    kind on every request would put a scan inside the hot path (and the
  //    quadratic budget would rightly count it); an integer maintained by the two
  //    places that add and remove cannot disagree with the map.
  let roots = 0;
  let files = 0;
  let fileChars = 0;

  /** Drops one entry and releases its watchers. Idempotent. */
  function drop(key) {
    const entry = entries.get(key);
    if (entry === undefined) return;
    entries.delete(key);
    if (entry.kind === 'file') {
      files -= 1;
      fileChars -= entry.text.length;
    } else {
      roots -= 1;
    }
    closeEntry(entry);
  }

  /**
   * Arms one watcher per walked directory.
   * @param {string[]} dirs
   * @param {string} key
   * @returns {Array<{close: () => void}>|null} null ⇒ the root could not be
   *   watched, so it MUST NOT be cached.
   */
  function armWatchers(dirs, key) {
    const watchers = [];
    for (const dir of dirs) {
      // ⚠️ ALL OR NOTHING, unlike `watchOwnCode` which degrades per directory.
      //    There, a blind directory costs a delayed restart; here it would make
      //    us serve a document we were never told had changed. The two failures
      //    are not comparable, so the two policies are not either.
      try {
        watchers.push(watch(dir, () => drop(key)));
      } catch {
        closeEntry({ watchers });
        return null;
      }
    }
    return watchers;
  }

  return {
    /**
     * The cached read. A MISS reads the filesystem exactly as the uncached path
     * does, then keeps the result ONLY if every directory it walked could be
     * watched and the ceiling allows one more root.
     */
    read(dir, prefix) {
      const key = rootKey(dir, prefix);
      const hit = entries.get(key);
      if (hit !== undefined) return handOut(hit.snapshot);
      /** @type {string[]} */
      const dirs = [];
      // ⚠️ NO try/catch: an unreadable corpus is a real failure and belongs to the
      //    caller's fail-open, exactly as in `corpus.js`. Swallowing it here would
      //    cache an empty corpus — the injection would go silently mute.
      const snapshot = read(dir, prefix, dirs);
      // ⚠️ THE CEILING IS CHECKED AFTER THE READ, never before: the answer is the
      //    same either way, and refusing to READ would be a cache that breaks the
      //    engine instead of merely not helping it.
      if (roots >= maxRoots) return snapshot;
      const watchers = armWatchers(dirs, key);
      if (watchers === null) return snapshot;
      // ⚠️ A drop may already have fired between the read and here (the kernel does
      //    not wait for us). Storing anyway is safe: the event that mattered was
      //    about the bytes we JUST read, and any later change fires again on these
      //    same watchers.
      // ⚠️ NO `kind` HERE — see the map's type above: a root is what does not SAY it
      //    is a file, and the string 'root' had no reader at all.
      entries.set(key, { snapshot, watchers });
      roots += 1;
      return handOut(snapshot);
    },

    /**
     * The cached read of ONE file — the skill bodies. Same law as `read` above,
     * line for line: a MISS reads the disk exactly as the uncached path does, and
     * the result is kept ONLY if the directory could be watched and both bounds
     * allow one more file.
     *
     * 🛑 THE HAND-OUT IS THE STRING ITSELF, AND THAT IS SAFE ONLY BECAUSE IT IS A
     *    STRING. `read` copies its array of objects because a consumer could splice
     *    it or overwrite a `text` field and poison every later request — a
     *    corruption visible only on the SECOND call, i.e. never in a test that
     *    makes one. A JS string cannot be mutated, so there is nothing to copy and
     *    copying would only duplicate the very megabytes we came here to stop
     *    duplicating. ⚠️ The day this returns anything but a string, it needs
     *    `handOut`'s treatment.
     * ⚠️ NO try/catch: an unreadable skill file is a real failure and belongs to
     *    the CALLER's fail-open (the adapter falls back to its pointer body).
     *    Swallowing it here would cache an empty skill — silently.
     */
    /**
     * A FACT DERIVED FROM A WHOLE ROOT, computed ONCE per version of that root (2026-12-03, § O).
     * 🔑 The memo lives ON the root entry, so the kernel event that drops the entry drops the
     *    fact with it: never a TTL, never a second invalidation path. A root the cache could not
     *    hold (ceiling, unwatchable) is computed afresh, exactly like its read.
     * 🛑 `fn` MUST depend on the snapshot ONLY — anything else it reads would go stale here.
     */
    derive(dir, prefix, name, fn) {
      const known = entries.get(rootKey(dir, prefix));
      if (known !== undefined && known.derived && known.derived.has(name)) return known.derived.get(name);
      const fresh = this.read(dir, prefix);
      const hit = entries.get(rootKey(dir, prefix));
      const value = fn(fresh);
      if (hit === undefined) return value;
      if (!hit.derived) hit.derived = new Map();
      hit.derived.set(name, value);
      return value;
    },

    readFile(file) {
      const key = fileKey(file);
      const hit = entries.get(key);
      if (hit !== undefined) return hit.text;
      /** @type {string[]} */
      const dirs = [];
      const text = readOne(file, dirs);
      // ⚠️ BOTH BOUNDS CHECKED AFTER THE READ, never before: the answer is the same
      //    either way, and refusing to READ would be a cache that breaks the engine
      //    instead of merely not helping it.
      if (files >= maxFiles) return text;
      if (fileChars + text.length > maxFileChars) return text;
      const watchers = armWatchers(dirs, key);
      if (watchers === null) return text;
      entries.set(key, { kind: 'file', text, watchers });
      files += 1;
      fileChars += text.length;
      return text;
    },

    /** Drops everything and releases every watcher. Used by `disableCache`. */
    invalidateAll() {
      const keys = [...entries.keys()];
      for (const k of keys) drop(k);
    },

    /** @returns {number} resident roots — the observable the root ceiling bounds. */
    size() {
      return roots;
    },

    /** @returns {number} resident files — the observable the file ceiling bounds. */
    fileCount() {
      return files;
    },

    /**
     * @returns {number} kernel watchers currently armed.
     * 🛑 THE OBSERVABLE THAT PROVES "ONE WATCH PER WALKED DIRECTORY", and without it
     *    that invariant is unprovable from outside: a set nobody can count is a set
     *    nobody can prove. It also names a REAL bounded OS resource — an inotify
     *    watch and a file descriptor are finite, on a daemon that runs for weeks.
     * ⚠️ A TRAVERSAL, admissible ONLY because this is an observability accessor.
     *    NEVER call it from `read`/`readFile`: those keep exact integer counters
     *    precisely so no scan of the map ever enters the hot path.
     */
    watcherCount() {
      let n = 0;
      for (const e of entries.values()) n += e.watchers.length;
      return n;
    },
  };
}

module.exports = { createCorpusCache, rootKey, fileKey, MAX_ROOTS, MAX_FILES, MAX_FILE_CHARS };
