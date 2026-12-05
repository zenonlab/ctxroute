// ctxroute GATE for Claude Code, through a mod: ONE whole answer per tool call.
//
// Why a mod: a settings hook is capped at 10,000 characters per output, so the
// gate is wired as N frames; and when several frames refuse one call, Claude
// Code keeps ONE refusal reason, so a refusing document larger than a frame
// reached the agent as its last chunk only. A mod answers a tool call with ONE
// string, whole up to Claude Code's 100,000-character wall (documented and
// measured).
//
// What it does, and nothing more:
// - It asks the daemon's mod route (`/mod`) with the SAME payload a PreToolUse
//   frame sends, and maps the answer: `deny` refuses the call, `context` is
//   handed to the model after the tool's result (where a frame's
//   `additionalContext` lands too).
// - The daemon then marks this tool call as taken over, so the frames of the
//   SAME call (they run after mods, by Claude Code's chain order) fall silent.
//
// Rules this file keeps:
// - It DECIDES NOTHING. Every decision is the daemon's, through the code path
//   the frames run. This file only translates a payload and an answer.
// - Any doubt means `next(e)` UNTOUCHED: no daemon, no URL, an unknown agent,
//   a thrown error. Nothing is marked then, so the frames serve the call exactly
//   as before. The mod can only ADD a channel, never remove the working one.
// - The address is never typed here: the ONE shipped binary's
//   `hook mod-endpoint` asks its owner (the configured endpoint + the route
//   table), once per session. No Node runs: the door is the binary.
// - The binary is found by ONE rule, `binary()` below: `CTXROUTE_BIN` when set,
//   else the clone's release build, reached from this plugin's own folder
//   (`$.plugin.root`): the plugin lives at `<ctxroute>/mods/ctxroute-gate`.
import type { Register } from 'claude-code'

// The keys of `tool.call`'s input that are not the tool's own arguments
// (mod API: `tool`, `tool_use_id` and `consent` are reserved, `agentId` names
// the loop, `requestMeta` belongs to hooks). Everything else IS `tool_input`.
const NOT_ARGUMENTS = new Set(['tool', 'tool_use_id', 'agentId', 'consent', 'requestMeta'])

type Answer = { deny?: string; context?: string; systemMessage?: string }

// undefined = not asked yet; null = unavailable for this session (the frames
// serve). A module variable: a reload starts it over, which is the right life.
let url: string | null | undefined

// The ONE rule that names the shipped binary for this plugin, written once:
// `CTXROUTE_BIN` when it is set and non-empty, else `<clone>/target/release/ctxroute`
// (`.exe` when the engine runs on Windows), the clone being two folders above this
// plugin. WARNING: never `node`, never a search of PATH: a guessed program is a
// door that answers nothing, and any failure here leaves the frames serving.
async function binary($: any): Promise<string> {
  const declared = await $.env.get('CTXROUTE_BIN')
  if (typeof declared === 'string' && declared !== '') return declared
  const { sysname } = await $.session.machine()
  return `${$.plugin.root}/../../target/release/ctxroute${sysname === 'Windows_NT' ? '.exe' : ''}`
}

async function modUrl($: any): Promise<string | null> {
  if (url !== undefined) return url
  try {
    // The harness is DECLARED here, once: this plugin is Claude Code's shell, and the
    // daemon reads its capacity and identity from the profile under this id.
    const ran = await $.process.run([await binary($), 'hook', 'mod-endpoint', '--harness', 'claudeCode'], { timeoutMs: 10000 })
    const parsed = JSON.parse(ran.stdout)
    url = typeof parsed.url === 'string' && parsed.url !== '' ? parsed.url : null
  } catch {
    url = null
  }
  return url
}

// The PreToolUse payload, field for field what a frame receives - or null when
// one of its facts cannot be supplied, so the frames keep the call.
async function payloadFor($: any, e: any): Promise<object | null> {
  const tool_input: Record<string, unknown> = {}
  for (const [k, v] of Object.entries(e)) if (!NOT_ARGUMENTS.has(k)) tool_input[k] = v
  const payload: Record<string, unknown> = {
    hook_event_name: 'PreToolUse',
    session_id: await $.session.id(),
    cwd: await $.session.cwd(),
    tool_name: e.tool,
    tool_input,
    tool_use_id: e.tool_use_id,
  }
  if (typeof e.agentId === 'string' && e.agentId !== '') {
    // A sub-agent's TYPE decides `type:<agent>` documents: without it the call
    // stays with the frames, which receive it from the harness.
    const agent = (await $.agent.list()).find((a: any) => a.id === e.agentId)
    if (!agent || typeof agent.type !== 'string') return null
    payload.agent_id = e.agentId
    payload.agent_type = agent.type
  }
  return payload
}

async function ask($: any, e: any): Promise<Answer | null> {
  if (typeof e.tool_use_id !== 'string' || e.tool_use_id === '') return null
  const target = await modUrl($)
  if (target === null) return null
  const payload = await payloadFor($, e)
  if (payload === null) return null
  const res = await $.http.fetch(target, {
    method: 'POST',
    headers: { 'content-type': 'application/json' },
    body: JSON.stringify(payload),
  })
  if (!res.ok) return null
  const answer = JSON.parse(res.text)
  return answer && typeof answer === 'object' ? answer : null
}

async function gate($: any, e: any, next: any) {
  let answer: Answer | null
  try {
    answer = await ask($, e)
  } catch {
    answer = null
  }
  if (answer === null) return next(e)
  $.ui.status(typeof answer.systemMessage === 'string' && answer.systemMessage !== '' ? answer.systemMessage : undefined)
  if (typeof answer.deny === 'string') return { deny: answer.deny }
  const ran: any = await next(e)
  if (typeof answer.context !== 'string' || answer.context === '') return ran
  // Another hook refused the call after the daemon decided: the knowledge was
  // already counted as delivered, so it rides on that refusal instead of being
  // dropped with the result that never came.
  if (typeof ran.deny === 'string') return { deny: `${ran.deny}\n\n${answer.context}` }
  return { ...ran, context: [...(ran.context ?? []), answer.context] }
}

export const register: Register = (on) => {
  on('tool.call', gate).catch(($, e, next) =>
    // A failure anywhere above lets the call go on as if this mod were absent:
    // `next(e)` replays what an earlier `next` already settled, or runs the
    // chain beneath (the frames) when it was never called. Never a refusal of
    // the mod's own making.
    next(e),
  )
}
