---
mode: "smart"
threshold: 30
rules: [{"pattern":"declfor-gate.test.js","scope":["skill","declfor","frontmatter.posesettings","settingregistry","enforce","gate.js"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}}]
---
# declfor-gate.test.js — a FILTERED decision key is a DEAD key (2026-08-06) (3/3)
🛑 **THE FILE SOURCE DOES NOT HAVE THIS RISK** (it passes the WHOLE frontmatter). ✅ **`mcp` and `skill` NO LONGER COPY KEY BY KEY (23/09/2026)**: both `declFor` are `frontmatter.poseSettings`, ONE loop over the setting registry (`settingRegistry()`), so a setting added there is posed by every source with no edit — the class that let `enforce` go inert is closed by construction, not by vigilance. This gate stays: it is what proves the loop really poses every key `gate.js` resolves. Reddening proven by real sabotage on 2026-08-06.
