// ctxroute `wrapUp` SENSOR for Claude Code (EXPERIMENTAL).
//
// What it does: after each main-thread turn the engine raises `session.measure`
// with the live context fill (`context.percent`, documented in the mod API as
// "compare them with your own threshold here"). When the fill moved, this mod
// hands it to ctxroute's sensor door, the ONE shipped binary's
// `hook wrap-up-observe`, which records it for the end-of-turn judge
// (`hook wrap-up-stop`). No Node runs.
//
// Rules this file keeps:
// - It OBSERVES and never changes the event: `next(e)` is always returned.
// - It never waits for ctxroute: the hand-off runs unawaited, so a slow or
//   absent ctxroute costs one observation, never a turn.
// - It decides nothing. The threshold, the judges and the option's switch live
//   in ctxroute; this file only carries the fact. A threshold read here would be
//   a second copy of a setting, and two copies drift.
// - The binary is found by ONE rule, `binary()` below: `CTXROUTE_BIN` when set,
//   else the clone's release build reached from this plugin's own folder
//   (`$.plugin.root`), never from a path typed elsewhere: the plugin lives at
//   `<ctxroute>/mods/wrap-up-sensor`.
import type { Register } from 'claude-code'

// The ONE rule that names the shipped binary for this plugin, written once:
// `CTXROUTE_BIN` when it is set and non-empty, else `<clone>/target/release/ctxroute`
// (`.exe` when the engine runs on Windows), the clone being two folders above this
// plugin. WARNING: never `node`, never a search of PATH: a guessed program records
// nothing, and the hand-off is unawaited, so a failure costs one observation.
async function binary($: any): Promise<string> {
  const declared = await $.env.get('CTXROUTE_BIN')
  if (typeof declared === 'string' && declared !== '') return declared
  const { sysname } = await $.session.machine()
  return `${$.plugin.root}/../../target/release/ctxroute${sysname === 'Windows_NT' ? '.exe' : ''}`
}

type Fill = { tokens?: number; window: number; percent?: number }

// STOP: `context.percent` is measured against the MODEL's window (types 2.1.310:
//    "against the model's window", the status line's `used_percentage`), never
//    against the compaction window the user set (`autoCompactWindow`, 100k-1M).
//    Measured 2026-10-26: 1M model, 500k window, the sensor reported 40 % when
//    the session was at 80 % of its wall. The compaction window is the
//    breakdown's `rawMaxTokens`; `summary` estimates locally and sends no request.
//    IF the breakdown is missing, the model's figures go through unchanged: an
//    observation late against a lowered window beats no observation.
async function fillAgainstCompaction($: any, context: Fill): Promise<Fill> {
  const plain = { tokens: context.tokens, window: context.window, percent: context.percent }
  const usage = await $.session.usage({ breakdown: 'summary' }).catch(() => null)
  const wall = usage?.context?.breakdown?.rawMaxTokens
  if (!Number.isFinite(wall) || wall <= 0 || wall >= context.window || context.tokens === undefined) return plain
  return { tokens: context.tokens, window: wall, percent: Math.floor((context.tokens * 100) / wall) }
}

export const register: Register = (on) => {
  on('session.measure', async ($, e, next) => {
    const result = await next(e)
    const context = e.context
    if (!e.changed.includes('context') || context.percent === undefined) return result
    void (async () => {
      const session_id = await $.session.id()
      const cwd = await $.session.cwd()
      await $.process.run([await binary($), 'hook', 'wrap-up-observe'], {
        stdin: JSON.stringify({ session_id, cwd, context: await fillAgainstCompaction($, context) }),
        timeoutMs: 30000,
      })
    })().catch(() => undefined)
    return result
  })
}
