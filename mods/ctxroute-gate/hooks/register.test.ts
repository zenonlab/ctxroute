// Cells of the ctxroute gate mod, run by `claude plugin test mods/ctxroute-gate`.
// Zero model call, zero token: the tool call is raised by hand, the daemon is
// caught at `http.fetch`, the endpoint door at `process.run`, and the engine's
// own answer to the call sits beneath the plugin.
import { test, expect, mock } from 'claude-code/testing'

type Fetch = { url: string; init?: { method?: string; body?: string } }

// The engine beneath the plugin: the session's facts, the machine and the
// environment the binary is found from, the endpoint door, the daemon (whatever
// `daemon` answers), the agent list, and the tool's own result.
function engine(
  on: any,
  daemon: (body: any) => any,
  opts: { agents?: any[]; door?: any; tool?: any; env?: Record<string, string>; sysname?: string } = {},
) {
  const fetches: Fetch[] = []
  const runs: string[][] = []
  const tools: any[] = []
  mock.env(on, opts.env ?? {})
  on('session.machine', () => ({ value: { sysname: opts.sysname ?? 'Linux', release: '6.8', machine: 'x86_64', packageManagers: [], runtimes: [] } }))
  on('session.id', () => ({ value: 'sess-1' }))
  on('session.cwd', () => ({ value: '/work/project' }))
  on('agent.list', () => ({ value: opts.agents ?? [] }))
  on('ui.status', () => ({ value: undefined }))
  on('process.run', (_$: unknown, e: { argv: string[] }) => {
    runs.push(e.argv)
    const door = opts.door ?? { exitCode: 0, stdout: '{"url":"http://192.0.2.1:8787/mod?harness=claudeCode"}\n', stderr: '' }
    return { value: door }
  })
  on('http.fetch', (_$: unknown, e: Fetch) => {
    fetches.push(e)
    const body = JSON.parse(e.init!.body!)
    const answer = daemon(body)
    if (answer instanceof Error) throw answer
    return { value: { status: 200, ok: true, headers: {}, text: JSON.stringify(answer) } }
  })
  on('tool.call', (_$: unknown, e: any) => {
    tools.push(e)
    return opts.tool ?? { result: 'file content' }
  })
  return { fetches, runs, tools }
}

test('a refusal from the daemon refuses the call WHOLE, and the tool never runs', async ($, on) => {
  const big = 'R'.repeat(30000)
  const seen = engine(on, () => ({ deny: big }))
  const out: any = await $.tool.call({ tool: 'Read', tool_use_id: 'tu-1', file_path: '/x/a.js' } as any)
  expect(out.deny).toBe(big)
  expect(seen.tools.length).toBe(0)
})

test('the payload is the PreToolUse payload a frame receives, sent to the URL the door gave', async ($, on) => {
  const seen = engine(on, () => ({}))
  await $.tool.call({ tool: 'Read', tool_use_id: 'tu-2', file_path: '/x/b.js', limit: 5 } as any)
  expect(seen.fetches.length).toBe(1)
  expect(seen.fetches[0].url).toBe('http://192.0.2.1:8787/mod?harness=claudeCode')
  expect(seen.fetches[0].init!.method).toBe('POST')
  expect(JSON.parse(seen.fetches[0].init!.body!)).toEqual({
    hook_event_name: 'PreToolUse',
    session_id: 'sess-1',
    cwd: '/work/project',
    tool_name: 'Read',
    tool_input: { file_path: '/x/b.js', limit: 5 },
    tool_use_id: 'tu-2',
  })
})

test('knowledge arrives as context AFTER the tool result, the result itself untouched', async ($, on) => {
  const seen = engine(on, () => ({ context: 'DOC BODY' }))
  const out: any = await $.tool.call({ tool: 'Read', tool_use_id: 'tu-3', file_path: '/x/c.js' } as any)
  expect(seen.tools.length).toBe(1)
  expect(out.result).toBe('file content')
  expect(out.context).toEqual(['DOC BODY'])
})

test('nothing to say: the call goes on exactly as without the mod', async ($, on) => {
  const seen = engine(on, () => ({}))
  const out: any = await $.tool.call({ tool: 'Read', tool_use_id: 'tu-4', file_path: '/x/d.js' } as any)
  expect(seen.tools.length).toBe(1)
  expect(out.result).toBe('file content')
  expect(out.context).toBeUndefined()
})

test('the endpoint door is asked ONCE per session, never per tool call', async ($, on) => {
  const seen = engine(on, () => ({}))
  await $.tool.call({ tool: 'Read', tool_use_id: 'tu-5', file_path: '/x/e.js' } as any)
  await $.tool.call({ tool: 'Read', tool_use_id: 'tu-6', file_path: '/x/f.js' } as any)
  expect(seen.runs.length).toBe(1)
  // The door is the shipped binary, never node: the clone's release build by default.
  expect(seen.runs[0][0].endsWith('/../../target/release/ctxroute')).toBe(true)
  expect(seen.runs[0].slice(1, 3)).toEqual(['hook', 'mod-endpoint'])
  // The plugin DECLARES its harness: the daemon reads that profile, never a hard-coded one.
  expect(seen.runs[0].slice(3)).toEqual(['--harness', 'claudeCode'])
  expect(seen.fetches.length).toBe(2)
})

test('the binary is CTXROUTE_BIN when it is declared', async ($, on) => {
  const declared = engine(on, () => ({}), { env: { CTXROUTE_BIN: '/opt/ctxroute/bin/ctxroute' } })
  await $.tool.call({ tool: 'Read', tool_use_id: 'tu-12', file_path: '/x/k.js' } as any)
  expect(declared.runs[0][0]).toBe('/opt/ctxroute/bin/ctxroute')
})

test('on Windows the release build is ctxroute.exe', async ($, on) => {
  const windows = engine(on, () => ({}), { sysname: 'Windows_NT' })
  await $.tool.call({ tool: 'Read', tool_use_id: 'tu-13', file_path: '/x/l.js' } as any)
  expect(windows.runs[0][0].endsWith('/../../target/release/ctxroute.exe')).toBe(true)
})

test('daemon unreachable: the call goes on untouched (the frames keep serving it)', async ($, on) => {
  const seen = engine(on, () => new Error('ECONNREFUSED'))
  const out: any = await $.tool.call({ tool: 'Read', tool_use_id: 'tu-7', file_path: '/x/g.js' } as any)
  expect(seen.tools.length).toBe(1)
  expect(out.result).toBe('file content')
})

test('no URL from the door: the daemon is never asked and the call goes on', async ($, on) => {
  const seen = engine(on, () => ({ deny: 'never' }), { door: { exitCode: 0, stdout: '', stderr: '' } })
  const out: any = await $.tool.call({ tool: 'Read', tool_use_id: 'tu-8', file_path: '/x/h.js' } as any)
  expect(seen.fetches.length).toBe(0)
  expect(out.result).toBe('file content')
})

test('a sub-agent of KNOWN type is served with its id and type', async ($, on) => {
  const seen = engine(on, () => ({}), { agents: [{ id: 'ag-1', type: 'general-purpose' }] })
  await $.tool.call({ tool: 'Read', tool_use_id: 'tu-9', file_path: '/x/i.js', agentId: 'ag-1' } as any)
  const body = JSON.parse(seen.fetches[0].init!.body!)
  expect(body.agent_id).toBe('ag-1')
  expect(body.agent_type).toBe('general-purpose')
  expect(body.tool_input).toEqual({ file_path: '/x/i.js' })
})

test('a sub-agent of UNKNOWN type stays with the frames: the daemon is not asked', async ($, on) => {
  const seen = engine(on, () => ({ deny: 'never' }), { agents: [] })
  const out: any = await $.tool.call({ tool: 'Read', tool_use_id: 'tu-10', file_path: '/x/j.js', agentId: 'ag-404' } as any)
  expect(seen.fetches.length).toBe(0)
  expect(out.result).toBe('file content')
})

test('another hook refuses after the daemon decided: the knowledge rides on that refusal', async ($, on) => {
  engine(on, () => ({ context: 'OWED DOC' }), { tool: { deny: 'blocked by a guard' } })
  const out: any = await $.tool.call({ tool: 'Bash', tool_use_id: 'tu-11', command: 'ls' } as any)
  expect(out.deny).toContain('blocked by a guard')
  expect(out.deny).toContain('OWED DOC')
})
