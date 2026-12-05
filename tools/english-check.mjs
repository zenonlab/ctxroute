// G5, language half: every comment, doc line and commit message of this repository is English.
// Reuses the Node repository's OWN detector and verdict (one judge for both trees, never two that
// disagree): `src/commit-msg-lang.js` (verdict, 90-character floor) and `eld/large`.
//   node tools/english-check.mjs <workspace>      (CTXROUTE_NODE_ORACLE = absolute path of the Node repo)
// Exit: 0 every text English or undecidable, 1 offenders listed, 2 could not measure.
// WARNING: exit 2 exists so "could not measure" is never read as "clean".
import { execFileSync } from 'node:child_process';
import { readFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { isAbsolute, join } from 'node:path';
import { pathToFileURL } from 'node:url';

function cannot(reason) {
  process.stderr.write(`english-check: CANNOT MEASURE - ${reason}\n`);
  process.exit(2);
}

const root = process.argv[2];
const repo = process.env.CTXROUTE_NODE_ORACLE;
if (!root) cannot('usage: node tools/english-check.mjs <workspace>');
if (!repo || !isAbsolute(repo)) cannot('CTXROUTE_NODE_ORACLE must be the absolute path of the Node repository');

let verdict;
let eld;
try {
  ({ verdict } = createRequire(join(repo, 'package.json'))('./src/commit-msg-lang.js'));
  // The entry is read from the package's own export map, never typed here.
  const pkgDir = join(repo, 'node_modules', 'eld');
  const entry = JSON.parse(readFileSync(join(pkgDir, 'package.json'), 'utf8')).exports['./large'].import;
  ({ eld } = await import(pathToFileURL(join(pkgDir, entry)).href));
} catch (err) {
  cannot(`detector not loadable from the Node repository (${err.message})`);
}

// Prose of a file: comment lines of code and config, every line of Markdown.
function prose(file, text) {
  const lines = text.split('\n');
  if (file.endsWith('.md')) return lines.join('\n');
  const marker = file.endsWith('.rs') || file.endsWith('.mjs') ? /^\s*\/\/[/!]?\s?/ : /^\s*#\s?/;
  return lines.filter((l) => marker.test(l)).map((l) => l.replace(marker, '')).join('\n');
}

const files = execFileSync('git', ['-C', root, 'ls-files', '--cached', '--others', '--exclude-standard'], { encoding: 'utf8' })
  .split('\n').filter(Boolean);
const detect = (t) => eld.detect(t);
let judged = 0;
const offenders = [];
for (const file of files) {
  const v = verdict(prose(file, readFileSync(join(root, file), 'utf8')), detect);
  if (v.judged) judged += 1;
  for (const o of v.offenders) offenders.push(`${file}: [${o.language}] ${o.text.slice(0, 100)}`);
}
const messages = execFileSync('git', ['-C', root, 'log', '--format=%H%x00%B%x01'], { encoding: 'utf8' })
  .split('\x01').map((m) => m.trim()).filter(Boolean);
for (const m of messages) {
  const [sha, body] = m.split('\x00');
  const v = verdict(body, detect);
  if (v.judged) judged += 1;
  for (const o of v.offenders) offenders.push(`commit ${sha.slice(0, 7)}: [${o.language}] ${o.text.slice(0, 100)}`);
}
// Anti-vacuity: a detector that judged nothing saw nothing.
if (judged === 0) cannot('no text long enough to judge: the check would be blind');
process.stdout.write(`${judged} text(s) judged, ${offenders.length} not English\n`);
for (const o of offenders) process.stdout.write(`  - ${o}\n`);
process.exit(offenders.length ? 1 : 0);
