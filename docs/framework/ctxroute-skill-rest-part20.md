---
mode: "smart"
threshold: 30
rules: [{"pattern":"ctxroute","exclude":["explain.js","ctxroute/docs/","ctxroute-config.json","NOSKILL"],"scope":["explain.js","tool:","session"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"],"match":["-command","-commandPaths"]}}]
---
# ctxroute-skill-rest (20/29)
## Triggering on an ACTION (a command), not a PLACE — the recipe
The founding use case is an ACTION (a payment click), but the vocabulary exposes PLACES by default:
```yaml
tool: ["*"]                                  # WHO acts — `*` = ANY tool
scope: ["docker run", "systemctl enable"]    # WHAT IT DOES (scope sees ALL params, any depth)
```
`match` is useless here (paths + POSIX shell command only). `scope` is the only operator that sees ALL parameters, at ANY nesting depth (recursively flattened, bounded at 20 levels/262,144c, truncation stated by `explain.js`) — but it never triggers alone, hence the `tool:` wildcard opening the door. Wildcard WITHOUT `scope` or `exclude` is RED (would inject on every tool call — a truly universal doc belongs in `docs/session/`). Check with `node tools/explain.js --doc <name> --tool X --input '{...}'` — never a homemade probe harness, it will get the format wrong.
