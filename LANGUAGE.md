# The ctxroute language — public reference (derived, never hand-copied)

⚠️ The `AUTO` blocks below are **generated from the engine's constants**
(`node language-doc.js --write`) and a gate fails if they drift. Never edit
them by hand. Prose carries judgement only — never a value or a behavior
(a copied fact drifts; a derived one cannot).

## What this language is

A **declarative, deliberately non-Turing-complete DSL** for programming
traceable context-injection workflows: you DESCRIBE when a piece of knowledge
must reach an agent's gesture (a tool call), the machine delivers it —
predictable and explainable. The domain is finite, so its expressiveness is
**proven by exhaustive enumeration**, not hoped.

Expressiveness here is a **product of two factors**, and both are measured:

- **Combinators**, over a fixed observable universe: the expressible set is exactly
  `{f | f(empty gesture) = false}` — complete, up to the load-bearing constraint
  that nothing injects on a gesture that contains nothing (knowledge rides on
  FACTS, never on guessed intent).
- **Observables**: the language can discriminate on every fact the harness
  contract delivers, positively and negatively — or the cell is declared blind
  with its reason.

⚠️ Neither factor may be quoted alone as "the language is complete": proving one
and concluding on the product is a dropped hypothesis, and it is a fault this
project has actually committed.

## Vocabulary (CLOSED — one concept, one word, everywhere)
<!-- AUTO:vocabulary -->
File doc keys: `match` · `mcp` · `rules` · `tool` · `inject` · `scope` · `exclude` · `keys` · `rank` · `note` · `mode` · `threshold` · `driftUnit` · `enforce` · `category` · `response` · `cost` · `gap` · `tiers`
`rules` entry keys: `pattern` · `scope` · `exclude` · `keys` · `rank`
Triggers: `match` · `rules` · `tool` · tool wildcard `*` · `inject: never` disarms
Unknown key ⇒ doc REJECTED (never silently ignored).
<!-- /AUTO -->

Every word answers ONE of four questions, and a doc answers each of them or
inherits the answer: **WHEN** does it fire · **FOR WHOM** · **AT WHAT RHYTHM** ·
**UNDER WHAT PRESSURE**. Only the first is required; the three others narrow it.

## 1. WHEN — the gesture that fires it

```yaml
tool: ["*"]
scope: ["docker run"]
```

**The closed boolean base — three operators, never a fourth.**

- **Trigger** (`match` / `rules` / `tool`, or the doc's PATH on the MCP
  channel): ∃ — at least one pattern present fires the rule.
- **`scope`**: ∃ filter over ALL parameter values, at any depth. Two forms:
  flat list = OR · grouped `[["a","b"],["c"]]` = AND of ORs. Mixed forms are
  refused (ambiguity, not capability, is the danger).
- **`exclude`**: ∀¬ over all values ∪ the triggering context — the quantifier dual
  of `scope`, over a STRICTLY LARGER universe: `scope` reads the params,
  `exclude` reads the params AND the triggering context (the tool name, the
  biting candidate). One motif present anywhere in that universe ⇒ no injection.
  ⚠️ Consequence, stated: a fact carried only by the context is reachable
  NEGATIVELY and not positively.
- **`keys`** (orthogonal — it adds no connective): chooses WHICH parameter
  keys the three operators above may read at all. Flat list = the same
  universe for the three axes · `{match, scope, exclude}` = one per axis.
  A `-name` REMOVES a key from the default universe; a bare name REPLACES
  that universe entirely, so an entry may also WIDEN — reading a key the
  profile does not declare, payload keys included. "Replaces" is absolute
  and identical on the three axes: one declaration, one meaning.
  It never triggers on its own, and declaring it alone is refused.
- A motif matches **inside a single value**, never across two adjacent ones.
- Global target filter: `filterMode`/`filterList` (whitelist/blacklist over
  tool names, MCP server names, or `*`), cascading `defaults.{source}` >
  global — and every exclusion it makes is observable, never silent.

**Reacting to what a tool ANSWERED — `response`.** Every other word reads what the agent SENT.
`response: {"scope": [...], "exclude": [...]}` (inline JSON, one line) makes a doc wait for the
tool's answer: it is decided AFTER the action, only if the answer satisfies its filters (same
semantics as `scope`/`exclude`, over every text of the answer; a JSON text is read as what it
encodes, key names never match). It narrows, never triggers. It cannot be combined with
`enforce: true` (an action that already ran cannot be refused). A harness whose post-tool hook
cannot add context never delivers such a doc — `doctor --harness` names it.

**Off by default, and NOT recommended on an http-lane harness (Claude Code).** The moment after the
answer only exists when `afterFrames` is declared (absent or `0` = off). Measured on Claude Code: every
tool call then pays extra POSTs to the daemon (~20-30 ms) and prints extra status lines, and a chunk the
daemon finished sending can still be lost to a reset connection (the harness never acknowledges receipt).
On a `command`-lane harness (Codex) none of that applies. Turn it on only for a real `response` doc.

## 2. FOR WHOM — who is acting

```yaml
category: ["role:subagent", "-type:Explore"]
```

`match`/`scope`/`exclude` say WHAT the gesture contains and never see
who performs it; `category` is the one word for WHO. It narrows, never triggers. A context carries the
categories a policy declared plus the identity ctxroute derives from the harness payload: `role:main`,
`role:subagent`, `type:<agent type>` (reserved, never declarable). Forms are those of `scope`: a flat list
is one group (any of its names), a list of lists is an AND of groups, never both mixed. A leading `-`
subtracts: the example above reaches every sub-agent except Explore, never the main
agent. Fail-closed: an unmet name excludes, and so does a `-name` on an identity the harness did not
deliver. Docs in the session folder reach every context that starts — the main session and each
sub-agent — and take `category` too (identity words only: nothing is declared yet at a start). A depth
is not a fact (no harness names a sub-agent's parent) and is refused.

## 3. AT WHAT RHYTHM — how often, and whether it refuses

```yaml
mode: smart
threshold: 5
driftUnit: turn
```

<!-- AUTO:cadence -->
`mode`: `dumb` · `once` · `smart` · `driftUnit`: `tool` · `turn`
Cascade: entry > `defaults.{source}` > global > framework default.
<!-- /AUTO -->
`dumb` = every gesture · `once` = once per context (reset at compaction) ·
`smart` = once, then re-inject after `threshold` foreign ticks (`driftUnit`).
`enforce: true` refuses the gesture instead of informing (a guardrail — the
gate is fail-open by contract, never a security boundary). A refusal is never
followed by a refusal: the redone gesture always passes.

## 4. UNDER WHAT PRESSURE — what the context already holds

```yaml
match: src/
mode: once
gap: {"share": "10%"}
tiers: [{"share": "50%", "mode": "smart", "threshold": 20}, {"share": "85%", "enforce": "lock"}]
```

The first three questions are about the GESTURE. This one is about the CONTEXT:
how much ctxroute has already delivered since the last compaction, in characters,
and — where the harness reports its compaction window — as a share of that window.
Every word below is off unless declared, and declaring none of them measures nothing.

**Reacting to what the engine has delivered — `cost`.** `cost: {"gesture": N, "session": M}` (inline
JSON, one line, at least one level, in characters) keeps a doc out until the volume delivered crosses
a level: `gesture` is this action, `session` is everything since the last compaction, and `share`
compares that volume to the compaction window. The doc then
arrives with one line of figures naming the heaviest docs. It only ever adds a doc: what the others
receive never changes. Each crossing also leaves
a `cost-crossed` event in the hooks journal, for any script of yours to read. It cannot be combined
with `response`, and it is refused in `docs/session/`.

**Spacing the repeats — `gap`.** `gap: {"chars": N, "share": "N%"}` makes a RE-delivery also wait for
that much volume since the doc was last delivered. It never touches a first delivery.

**Changing regime as the context fills — `tiers`.** A list of steps, each naming a `share` and any of the
rhythm words; the highest step reached replaces the doc's rhythm. A step may say
`enforce: "lock"` — and only a step may: every gesture the doc bites is then refused, with its body,
with no alternation, until the compaction empties the context. Each refused gesture adds to the context,
so the lock ends in a finite number of gestures; the doc's `scope`/`exclude` are the way out you leave
open (repairing docs, delegating). A doc entering a new step leaves one `tier-crossed` event in the journal.

⚠️ An unknown window crosses nothing: every `share` and every step stays inert, never guessed —
`doctor --harness` names the harnesses where it is unknown, and `explain.js` says so too and simulates
one with `--pressure N%`. `gesture`, `session` and `gap.chars` work everywhere.

## Bounds (measured, announced when crossed)
<!-- AUTO:bounds -->
`scope` is BOUNDED: 20 nesting levels · 262144 characters.
Beyond that the value is truncated ⇒ `scope` goes mute — and `explain.js` says so.
<!-- /AUTO -->

## How it is proven (what an auditor should check)

- **Independent executable model** (`language-spec.js`, written from intent) +
  **exhaustive differential** against the real engine — all four sources
  covered, hundreds of thousands of cases per run.
- **A second independent model for questions 2 to 4** (`cadence-spec.js`):
  whether a selected doc is delivered and whether the gesture is refused,
  pressure included, confronted exhaustively with the engine.
- **Atoms table** (`language-atoms.test.js`): every source × projection ×
  operator cell probed by behavior; a blind cell without a written,
  dated justification is red.
- **Property-based laws** (monotonicity of `exclude`, writing-independence,
  flat/grouped `scope` parity) + **mutation testing at 100 %** with a
  per-file floor.
- **Harness conformity**: see `HARNESS-CONTRACT.md` — prove the contract on
  YOUR harness with `node doctor.js --harness <payload.json>`.
