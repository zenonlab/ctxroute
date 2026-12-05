#!/usr/bin/env node
'use strict';
// ═══════════════════════════════════════════════════════════════════════
// mod-endpoint.js — tells a harness's mod WHERE the daemon's mod route is
// ═══════════════════════════════════════════════════════════════════════
//
// 🔑 THE ADDRESS HAS ONE OWNER, AND THE MOD IS NOT IT. A mod (`mods/ctxroute-gate`
//    for Claude Code) has no Node: it reaches the daemon over its plugin API's HTTP
//    call, so it needs a URL. The listening address is resolved WHOLE at
//    `paths.httpEndpoint()` (env port > config key > default) and the route name
//    lives in `protocol-routes-pure`. Rebuilding either inside the mod would be the
//    "one truth, two places" class this repository closed four times on 2026-08-25
//    — a misspelt route does not even 404, the daemon answers it with the gate.
// 🔑 THE HARNESS IS DECLARED BY THE MOD (`--harness <id>`), exactly as a shared
//    spawned shell receives it from its wiring, and it travels in the URL
//    (`?harness=<id>`) so the daemon reads THAT harness's profile. A harness with
//    no `MOD_OUTPUT_BUDGET` entry gets NO URL: the mod then lets every call go on
//    and the frames serve it — never a URL the daemon would refuse on every call.
// ⚠️ ASKED ONCE PER SESSION by the mod (it keeps the answer in memory), never per
//    tool call: a process start per call is exactly the cost the http lane removed.
// ⚠️ PRINTS ONE JSON LINE, `{ "url": "http://host:port/mod?harness=<id>" }`, or
//    nothing. Fail-open like every shell here, but never in silence.

const { routes } = require('../protocol-routes-pure');

/**
 * The URL of the daemon's mod route for one declared harness.
 * @param {{host: string, port: number}} endpoint as `paths.httpEndpoint()` answers it
 * @param {string} harness a harness id the profile knows
 * @returns {string}
 */
function modUrl(endpoint, harness) {
  return `http://${endpoint.host}:${endpoint.port}${routes().mod}?harness=${encodeURIComponent(harness)}`;
}

module.exports = { modUrl };

if (require.main === module) {
  // 🛑 ARMED HERE, NEVER AT THE TOP: this module is also `require`d by its
  //    suite, and a deadline armed on load would kill the test runner.
  require('../deadline').arm();
  const { printThenExit, exitUnlessPrinting } = require('../stdout-exit');
  const log = require('../log');
  const { declaredHarnessId } = require('../lib-pure');
  const { MOD_OUTPUT_BUDGET } = require('../harness-profile');
  try {
    const harness = declaredHarnessId(process.argv, MOD_OUTPUT_BUDGET);
    if (harness === undefined) {
      log.hookError('mod-endpoint', new Error(`no known harness declared (--harness <id>, one of: ${Object.keys(MOD_OUTPUT_BUDGET).join(', ')})`));
      exitUnlessPrinting();
    } else {
      printThenExit(JSON.stringify({ url: modUrl(require('../paths').httpEndpoint(), harness) }));
    }
  } catch (err) {
    // fail-open: no URL, the frames keep serving — but never in silence.
    log.hookError('mod-endpoint', err);
    exitUnlessPrinting();
  }
}
