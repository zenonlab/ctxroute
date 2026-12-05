---
inject: never
note: "Generated facts of the language, kept whole for language-doc.js. The rules around them are in language-rules.md."
---
# The ctxroute language — derived from the CODE

The rules around these facts: `language-rules.md`.

<!-- AUTO:vocabulary -->
File doc keys: `match` · `mcp` · `rules` · `tool` · `inject` · `scope` · `exclude` · `keys` · `rank` · `note` · `mode` · `threshold` · `driftUnit` · `enforce` · `category` · `response` · `cost` · `gap` · `tiers`
`rules` entry keys: `pattern` · `scope` · `exclude` · `keys` · `rank`
Triggers: `match` · `rules` · `tool` · tool wildcard `*` · `inject: never` disarms
Unknown key ⇒ doc REJECTED (never silently ignored).
<!-- /AUTO -->

<!-- AUTO:bounds -->
`scope` is BOUNDED: 20 nesting levels · 262144 characters.
Beyond that the value is truncated ⇒ `scope` goes mute — and `explain.js` says so.
<!-- /AUTO -->

<!-- AUTO:cadence -->
`mode`: `dumb` · `once` · `smart` · `driftUnit`: `tool` · `turn`
Cascade: entry > `defaults.{source}` > global > framework default.
<!-- /AUTO -->
