// `cost` — REAL WIRING, real spawn of the real shell: only a spawn proves that the core reads the
// volume, persists it per context, and writes the reading into the delivered document.
// ⚠️ THE PAYLOAD SHAPE IS COPIED FROM `response-wiring.test.js`, itself copied from a real hook input.
import { test, beforeEach, afterAll } from 'vitest';
import assert from 'node:assert';
import { execFile } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import os from 'node:os';

const HOOKS = path.join(__dirname, '..', 'src', 'hooks');
const TMP = fs.mkdtempSync(path.join(os.tmpdir(), 'cost-wiring-test-'));
const FILEDOCS = path.join(TMP, 'docs');
const MCP_DOCS_DIR = path.join(TMP, 'mcp');
const STATE = path.join(TMP, 'state');
const CONFIG = path.join(TMP, 'config.json');
const SKILLS = path.join(TMP, 'skills');

function run(useId, frameArgs = []) {
  const payload = {
    session_id: 'cost-wire', cwd: 'C:/work', hook_event_name: 'PreToolUse', tool_name: 'Edit',
    tool_input: { file_path: 'C:/work/a.txt' }, tool_use_id: useId,
  };
  return new Promise((resolve) => {
    const child = execFile(process.execPath, [path.join(HOOKS, 'doc-inject.js'), ...frameArgs], {
      encoding: 'utf8',
      env: { ...process.env, CTXROUTE_FILEDOCS_DIR: FILEDOCS, CTXROUTE_DOCS_DIR: MCP_DOCS_DIR, CTXROUTE_STATE_DIR: STATE, CTXROUTE_CONFIG_PATH: CONFIG, CTXROUTE_SKILLS_DIR: SKILLS },
    }, (err, stdout) => resolve(stdout.trim() === '' ? '' : JSON.parse(stdout).hookSpecificOutput.additionalContext));
    child.stdin.end(JSON.stringify(payload));
  });
}
const watcher = (level) => fs.writeFileSync(path.join(FILEDOCS, 'watch.md'), `---\ntool: ["*"]\ncost: ${level}\nmode: dumb\n---\nTOO_MUCH_DELIVERED\n`);
const costFiles = () => (fs.existsSync(STATE) ? fs.readdirSync(STATE).filter((f) => f.startsWith('cost-')) : []);

beforeEach(() => {
  for (const d of [FILEDOCS, MCP_DOCS_DIR, STATE, SKILLS]) fs.rmSync(d, { recursive: true, force: true });
  for (const d of [FILEDOCS, MCP_DOCS_DIR, SKILLS]) fs.mkdirSync(d, { recursive: true });
  fs.writeFileSync(CONFIG, JSON.stringify({ mode: 'smart' }));
  fs.writeFileSync(path.join(FILEDOCS, 'big.md'), `---\ntool: ["Edit"]\nmode: dumb\n---\nBIG_DOC ${'x'.repeat(200)}\n`);
});
afterAll(() => fs.rmSync(TMP, { recursive: true, force: true }));

test('COST WIRING: above its level the doc arrives with the reading, and the rest is intact', async () => {
  watcher('{"gesture": 100}');
  const out = await run('u1');
  assert.match(out, /BIG_DOC/);
  assert.match(out, /TOO_MUCH_DELIVERED\n\[cost: this action \d+ c, since the last compaction \d+ c, heaviest: \S+ \d+ c\]\n\[source:/);
});

test('COST WIRING: below its level the doc stays silent and the delivery is the same', async () => {
  watcher('{"gesture": 100000}');
  const out = await run('u1');
  assert.match(out, /BIG_DOC/);
  assert.doesNotMatch(out, /TOO_MUCH_DELIVERED/);
});

test('COST WIRING: the session level accumulates from one action to the next', async () => {
  watcher('{"session": 300}');
  assert.doesNotMatch(await run('u1'), /TOO_MUCH_DELIVERED/);
  assert.match(await run('u2'), /TOO_MUCH_DELIVERED/);
});

test('COST WIRING: with no doc watching, nothing is measured and nothing is written', async () => {
  await run('u1');
  assert.deepStrictEqual(costFiles(), []);
});

test('COST WIRING: a crossing leaves one event in the hooks journal, a silence leaves none', async () => {
  const journal = path.join(STATE, 'ctxroute-hooks.log');
  watcher('{"gesture": 100000}');
  await run('u1');
  assert.ok(!fs.existsSync(journal) || !fs.readFileSync(journal, 'utf8').includes('cost-crossed'));
  watcher('{"gesture": 100}');
  await run('u2');
  assert.match(fs.readFileSync(journal, 'utf8'), /event=cost-crossed gesture=\d+ session=\d+ tool=Edit/);
});

test('COST WIRING: one action is counted once, however many frames serve it', async () => {
  const chars = () => JSON.parse(fs.readFileSync(path.join(STATE, costFiles()[0]), 'utf8')).chars;
  watcher('{"gesture": 100000}');
  await run('u1');
  const alone = chars();
  assert.ok(alone > 200, `suspicious count: ${alone}`);
  fs.rmSync(STATE, { recursive: true, force: true });
  await run('u1', ['--frame', '1', '--frames', '2']);
  await run('u1', ['--frame', '2', '--frames', '2']);
  assert.strictEqual(chars(), alone);
});

test('COST WIRING: a doc declaring it is refused when it contradicts `response`, and the rest still arrives', async () => {
  fs.writeFileSync(path.join(FILEDOCS, 'bad.md'), '---\ntool: ["*"]\ncost: {"gesture": 1}\nresponse: {"scope": ["x"]}\nmode: dumb\n---\nCONTRADICTORY\n');
  const out = await run('u1');
  assert.match(out, /BIG_DOC/);
  assert.doesNotMatch(out, /CONTRADICTORY/);
});
