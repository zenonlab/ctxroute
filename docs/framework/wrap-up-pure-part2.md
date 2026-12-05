---
mode: "smart"
threshold: 30
rules: [{"pattern":"wrap-up-pure.js","scope":["sensorsilent","isdue","silent_sensor_turns","sensorsilencesaid","maxnudges","atpercent","judgetimeoutseconds","ctxroute-config.schema.json","max_judge_timeout_seconds","wiring.json","command","problems","judge_contract_version","withobservation","decide","no-rebuilt-state-entry"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}}]
---
# wrap-up-pure.js — the DECISION of the `wrapUp` option (EXPERIMENTAL, 2026-10-04) (2/2)
🛑 **THE OPTION NEVER DIES IN SILENCE** (`sensorSilent`): the sensor belongs to the harness (a vendor may rename or drop its event), and without an observation `isDue` stays false for ever. Option on + `SILENT_SENSOR_TURNS` (3) turns in this context + no observation ever ⇒ the human is told ONCE per context (`sensorSilenceSaid`, purged at compaction). IF you change how observations arrive, you MUST keep this witness: it is the only thing that sees an ABSENT sensor.
⚠️ **THE BOUND IS THE ANTI-LOOP** (`maxNudges`): the harness doc itself warns a Stop block "can create an infinite loop". A BROKEN judge (could not start, overran) NEVER holds the session — named, then settled. No judge for the project = ONE nudge, then settled (nothing can prove "done").
⚠️ **IF you change a bound** (`atPercent` 1-99, `maxNudges` 1-20, `judgeTimeoutSeconds` 1-540), you MUST change `ctxroute-config.schema.json` in the same gesture — a cell confronts them; and `MAX_JUDGE_TIMEOUT_SECONDS` must stay below the 600 s of the Stop consumer in `wiring.json`.
⚠️ **A judge `command` is an ARGUMENT VECTOR** (`[program, ...args]`), never a command line: a line needs a shell, and the shell differs per OS. **A malformed setting switches the option OFF and is NAMED** (`problems`), never a guessed default. **The judge contract is versioned** (`JUDGE_CONTRACT_VERSION`): changing the JSON a judge receives means a new version, never a silent shape change — adopters' judges read it.
⚠️ `withObservation` and `decide` PROPAGATE the record (`{ ...s }`): a field added tomorrow must survive (rule `no-rebuilt-state-entry`).
