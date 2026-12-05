// ═══════════════════════════════════════════════════════════════════════
// mod-endpoint.test.js — the mod's URL comes from the address owner and the route owner
// ═══════════════════════════════════════════════════════════════════════
//
// 🛑 THE CLASS: one truth in two places. The mod has no Node, so it cannot call
//    `paths.httpEndpoint()`; were it to type an address or a route of its own,
//    the first change of either would leave it asking a door nobody answers —
//    or worse, the GATE route, which the daemon serves for any path it does not
//    recognise. This suite drives the REAL shell, spawned the way the mod's
//    `$.process.run(['node', door])` spawns it, and asserts the URL WRITTEN BY
//    HAND (never read back from the module under test).

import { test } from 'vitest';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { spawnSync } from 'node:child_process';
import { createRequire } from 'node:module';

const require_ = createRequire(import.meta.url);
const DOOR = path.join(path.dirname(new URL(import.meta.url).pathname.replace(/^\/([A-Za-z]:)/, '$1')), '..', 'src', 'hooks', 'mod-endpoint.js');

test('the URL is the declared address, the mod route and the declared harness', () => {
  const { modUrl } = require_('../src/hooks/mod-endpoint.js');
  assert.equal(modUrl({ host: '10.87.87.1', port: 8787 }, 'claudeCode'), 'http://10.87.87.1:8787/mod?harness=claudeCode');
  assert.equal(modUrl({ host: '127.0.0.1', port: 9001 }, 'a b'), 'http://127.0.0.1:9001/mod?harness=a%20b');
});

test('the REAL shell prints ONE JSON line with the URL the daemon listens on', () => {
  // ⚠️ An isolated configuration: the config key is the address the daemon
  //    binds, and the env port wins over it — the same precedence the daemon
  //    applies, read through the same owner.
  const tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'ctxroute-modendpoint-'));
  const config = path.join(tmp, 'config.json');
  fs.writeFileSync(config, JSON.stringify({ http: { host: '127.0.0.1', port: 8799 } }));
  // The journal of a refusal lands in the isolated state, never in the repository's.
  const env = { ...process.env, CTXROUTE_CONFIG_PATH: config, CTXROUTE_STATE_DIR: path.join(tmp, 'state') };
  delete env.CTXROUTE_HTTP_PORT;
  // argv COPIED from the mod: `['node', door, '--harness', 'claudeCode']`.
  const ran = spawnSync(process.execPath, [DOOR, '--harness', 'claudeCode'], { env, encoding: 'utf8' });
  assert.equal(ran.status, 0, `the door must exit 0, stderr: ${ran.stderr}`);
  assert.deepEqual(JSON.parse(ran.stdout), { url: 'http://127.0.0.1:8799/mod?harness=claudeCode' });

  const withPort = spawnSync(process.execPath, [DOOR, '--harness', 'claudeCode'], { env: { ...env, CTXROUTE_HTTP_PORT: '8801' }, encoding: 'utf8' });
  assert.deepEqual(JSON.parse(withPort.stdout), { url: 'http://127.0.0.1:8801/mod?harness=claudeCode' },
    'the env port must win exactly as it does for the daemon that binds it');
});

test('no harness, or one with no mod lane in the profile: NO URL, exit 0 (the frames keep serving)', () => {
  const tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'ctxroute-modendpoint-'));
  const config = path.join(tmp, 'config.json');
  fs.writeFileSync(config, JSON.stringify({ http: { host: '127.0.0.1', port: 8799 } }));
  const env = { ...process.env, CTXROUTE_CONFIG_PATH: config, CTXROUTE_STATE_DIR: path.join(tmp, 'state') };
  for (const argv of [[DOOR], [DOOR, '--harness', 'codex'], [DOOR, '--harness', 'toString']]) {
    const ran = spawnSync(process.execPath, argv, { env, encoding: 'utf8' });
    assert.equal(ran.status, 0, `fail-open: ${argv.slice(1).join(' ')} must exit 0`);
    assert.equal(ran.stdout, '', `${argv.slice(1).join(' ') || '(nothing)'} must print no URL — a URL the daemon refuses on every call is worse than none`);
  }
});
