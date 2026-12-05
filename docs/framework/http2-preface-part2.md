---
mode: "smart"
threshold: 30
rules: [{"pattern":"http2-preface-pure.js","scope":["http2-preface-pure.js'","createrequire","mutation-workflow-gate","http2.connect","clienterror","lifecycle-log-pure"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}}]
---
# 🔗 IF YOU TOUCH THIS FILE, YOU MUST ALSO TOUCH (2/2)
- 🛑 **IF YOU ADD A CELL, YOU MUST IMPORT THIS MODULE WITH A STATIC ESM IMPORT** (`import preface from '../src/http2-preface-pure.js'`), never `createRequire`: Stryker's module graph cannot see a dynamic require, so the module would be MUTATED while NO suite covers it — its mutants measured by nothing. `mutation-workflow-gate` reddens on exactly that.
- ⚠️ **THE WIRING IS WHAT BREAKS, so it has its own cell.** Cell ⑤ drives the REAL server with a REAL `http2.connect` client and asks the server when it has seen the bad opening (`clientError`) — ZERO temporal calls, because the authority KNOWS. Never replace that with a delay.
- ⚠️ **ONE SENTENCE PER PROCESS LIFE.** A misdeclared protocol fails on EVERY connection; a line per failure is the traffic-proportional writer `lifecycle-log-pure` exists to forbid.
