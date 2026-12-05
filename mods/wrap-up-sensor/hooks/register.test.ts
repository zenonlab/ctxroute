// Cells of the wrapUp sensor mod, run by `claude plugin test mods/wrap-up-sensor`.
// Zero model call, zero token: the engine's `session.measure` is raised by hand
// and the hand-off to ctxroute is caught at `process.run`.
import { test, expect, mock } from 'claude-code/testing'

type Run = { argv: readonly string[]; init?: { stdin?: string } }

function catchRuns(on: any, opts: { env?: Record<string, string>; sysname?: string } = {}): { runs: Run[]; next: () => Promise<Run> } {
  const runs: Run[] = []
  let wake: ((r: Run) => void) | null = null
  // The environment and the machine the binary is found from.
  mock.env(on, opts.env ?? {})
  on('session.machine', () => ({ value: { sysname: opts.sysname ?? 'Linux', release: '6.8', machine: 'x86_64', packageManagers: [], runtimes: [] } }))
  // The engine's own answer beneath the plugin: it echoes what moved.
  on('session.measure', (_$: unknown, e: { changed: string[] }) => ({ changed: e.changed }))
  on('session.id', () => ({ value: 'sess-1' }))
  on('session.cwd', () => ({ value: '/work/project' }))
  on('process.run', (_$: unknown, e: Run) => {
    runs.push(e)
    if (wake) wake(e)
    return { value: { exitCode: 0, stdout: '', stderr: '' } }
  })
  return { runs, next: () => new Promise<Run>((resolve) => { wake = resolve }) }
}

test('hands the fill to the ctxroute door when the context moved', async ($, on) => {
  const caught = catchRuns(on)
  const handed = caught.next()
  await $.session.measure({
    context: { tokens: 140000, window: 200000, percent: 70 },
    rateLimits: [],
    changed: ['context'],
  })
  const run = await handed
  // The door is the shipped binary, never node: the clone's release build by default.
  expect(run.argv[0].endsWith('/../../target/release/ctxroute')).toBe(true)
  expect(run.argv.slice(1)).toEqual(['hook', 'wrap-up-observe'])
  expect(JSON.parse(run.init!.stdin!)).toEqual({
    session_id: 'sess-1',
    cwd: '/work/project',
    context: { tokens: 140000, window: 200000, percent: 70 },
  })
})

test('the binary is CTXROUTE_BIN when it is declared, whatever the system', async ($, on) => {
  const declared = catchRuns(on, { env: { CTXROUTE_BIN: '/opt/ctxroute/bin/ctxroute' }, sysname: 'Windows_NT' })
  const handed = declared.next()
  await $.session.measure({ context: { tokens: 10, window: 100, percent: 10 }, rateLimits: [], changed: ['context'] })
  expect((await handed).argv[0]).toBe('/opt/ctxroute/bin/ctxroute')
})

test('on Windows the release build is ctxroute.exe', async ($, on) => {
  const windows = catchRuns(on, { sysname: 'Windows_NT' })
  const handed = windows.next()
  await $.session.measure({ context: { tokens: 10, window: 100, percent: 10 }, rateLimits: [], changed: ['context'] })
  expect((await handed).argv[0].endsWith('/../../target/release/ctxroute.exe')).toBe(true)
})

test('stays silent when only the rate limits moved', async ($, on) => {
  const caught = catchRuns(on)
  await $.session.measure({
    context: { tokens: 140000, window: 200000, percent: 70 },
    rateLimits: [],
    changed: ['rateLimits'],
  })
  expect(caught.runs.length).toBe(0)
})

test('stays silent before the first response of a window (no percent yet)', async ($, on) => {
  const caught = catchRuns(on)
  await $.session.measure({ context: { window: 200000 }, rateLimits: [], changed: ['context'] })
  expect(caught.runs.length).toBe(0)
})

test('never changes the event it observes', async ($, on) => {
  catchRuns(on)
  const result = await $.session.measure({
    context: { tokens: 10, window: 100, percent: 10 },
    rateLimits: [],
    changed: ['context'],
  })
  expect(result).toEqual({ changed: ['context'] })
})

test('rescales the fill on the compaction window when it is below the model window', async ($, on) => {
  const caught = catchRuns(on)
  on('session.usage', () => ({ value: { context: { window: 1000000, breakdown: { rawMaxTokens: 500000 } } } }))
  const handed = caught.next()
  await $.session.measure({
    context: { tokens: 400000, window: 1000000, percent: 40 },
    rateLimits: [],
    changed: ['context'],
  })
  const run = await handed
  expect(JSON.parse(run.init!.stdin!).context).toEqual({ tokens: 400000, window: 500000, percent: 80 })
})

test('hands the model figures unchanged when no compaction window is known', async ($, on) => {
  const caught = catchRuns(on)
  on('session.usage', () => ({ value: { context: { window: 1000000 } } }))
  const handed = caught.next()
  await $.session.measure({
    context: { tokens: 400000, window: 1000000, percent: 40 },
    rateLimits: [],
    changed: ['context'],
  })
  const run = await handed
  expect(JSON.parse(run.init!.stdin!).context).toEqual({ tokens: 400000, window: 1000000, percent: 40 })
})
