// The Node oracle: one long-lived process per Rust test binary, one JSON line per call over
// stdin/stdout. Request {"id":n,"call":"<closed name>","args":[...]}; answer {"id":n,"ok":v} or
// {"id":n,"err":"..."}. Values travel in a tagged envelope so what JSON cannot carry survives:
// {"$u":1} undefined, {"$n":"NaN"|"Infinity"|"-Infinity"|"-0"}, {"$map":[[k,v]...]},
// {"$set":[...]}, {"$obj":[[k,v]...]} for a plain object with a key starting with "$".
// The Node repository is found ONLY through CTXROUTE_NODE_ORACLE (absolute path), never guessed.
// WARNING: the call table is CLOSED: an unknown name is refused, so a typo can never compare
// nothing in silence. Each port phase adds its calls here, next to the Rust side that uses them.
import { createInterface } from 'node:readline';
import { createRequire } from 'node:module';
import { isAbsolute, join } from 'node:path';
import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';

const repo = process.env.CTXROUTE_NODE_ORACLE;
if (!repo || !isAbsolute(repo)) {
  process.stderr.write('oracle: REFUSED - CTXROUTE_NODE_ORACLE must be the absolute path of the Node repository\n');
  process.exit(2);
}
// Loaded lazily by the calls that need it, so `echo` works on any checkout.
const load = (rel) => createRequire(join(repo, 'package.json'))(rel);

// The environment a call of src/paths.js or src/log.js sees: the relevant variables are set or
// deleted for the call only, then restored, with argv; both resolve lazily, so nothing leaks.
const req0 = createRequire(import.meta.url);
const ENV_TOUCHED = ['CTXROUTE_CONFIG_PATH', 'CTXROUTE_DOCS_DIR', 'CTXROUTE_STATE_DIR', 'CTXROUTE_SESSIONDOCS_DIR', 'CTXROUTE_FILEDOCS_DIR',
  'CTXROUTE_FLEET_HOOKS_DIR', 'CTXROUTE_TRANSCRIPTS_DIR', 'CTXROUTE_SKILLS_DIR', 'CTXROUTE_SECRETS_DIR', 'CTXROUTE_HTTP_PORT',
  'APPDATA', 'XDG_CONFIG_HOME', 'USERPROFILE', 'HOME'];
const withEnv = (env, argv, fn) => {
  const saved = Object.fromEntries(ENV_TOUCHED.map((k) => [k, process.env[k]]));
  const savedArgv = process.argv;
  try {
    for (const k of ENV_TOUCHED) {
      if (Object.hasOwn(env, k)) process.env[k] = env[k];
      else delete process.env[k];
    }
    process.argv = argv;
    return fn();
  } finally {
    for (const k of ENV_TOUCHED) {
      if (saved[k] === undefined) delete process.env[k];
      else process.env[k] = saved[k];
    }
    process.argv = savedArgv;
  }
};
// Callbacks cannot cross the wire: a call taking `size`/`levelOf`/`labels` receives them as
// plain maps (doc -> value) and rebuilds the functions here, exactly as the engine passes them.
const fromMap = (m) => (doc) => m[doc];
const cost = () => load('./src/cost-pure.js');

const category = () => load('./src/category-pure.js');
const fm = () => load('./src/frontmatter.js');
// lib-pure.js exports many functions: one call reaches them, through THIS closed list only.
const LIB_FNS = new Set(['afterAnswer', 'momentInvocation', 'refusalNotice', 'declaredBudget', 'declaredHarness',
  'declaredHarnessId', 'parseFrameArgs', 'sanitizeSessionId', 'scopeId', 'serverName', 'toolSuffix', 'isSafePathSegment',
  'getByPath', 'thresholdFor', 'modeFor', 'isServerActive', 'resolvedTarget', 'targetExcluded', 'isFrameworkEnabled',
  'shouldShowNotification', 'formatSystemMessage', 'joinSystemMessage', 'shouldInjectFor', 'docCandidatePaths']);

const CALLS = {
  'category.namespaceOf': (n) => category().namespaceOf(n),
  'category.groupsOf': (raw) => category().groupsOf(raw),
  'category.declarationError': (raw) => category().declarationError(raw),
  'category.takeDeclaration': (raw) => category().takeDeclaration(raw),
  'category.startError': (raw) => category().startError(raw),
  'category.contextFacts': (declared, payload, identity) => category().contextFacts(declared, payload, identity),
  'category.admits': (groups, facts) => category().admits(groups, facts),
  'category.namesIdentity': (groups) => category().namesIdentity(groups),
  'categoryStore.categoriesOf': (state) => load('./src/category-store-pure.js').categoriesOf(state),
  'categoryStore.withCategories': (list) => load('./src/category-store-pure.js').withCategories(list),
  lib: (name, ...args) => {
    if (!LIB_FNS.has(name)) throw new Error(`unknown lib function ${JSON.stringify(name)}`);
    return load('./src/lib-pure.js')[name](...args);
  },
  'lib.constants': () => { const l = load('./src/lib-pure.js'); return { codes: l.REFUSAL_CODES, notice: l.REFUSAL_NOTICE }; },
  'profile.harness': () => load('./src/harness-profile.js'),
  'profile.derived': () => {
    const d = load('./src/derived-observables.js');
    return { DERIVED_OBSERVABLES: d.DERIVED_OBSERVABLES.map((o) => ({ name: o.name, from: o.from, witness: o.witness() })), DERIVED_NAMES: d.DERIVED_NAMES };
  },
  'profile.derive': (command) => {
    const d = load('./src/derived-observables.js');
    return { cwd: d.commandCwdCandidates(command), paths: d.commandPathCandidates(command), all: d.derivedCandidates(command) };
  },
  'profile.routes': () => load('./src/protocol-routes-pure.js').routes(),
  'fm.parse': (text) => fm().parse(text),
  'fm.validate': (data) => fm().validate(data),
  'fm.validateMcp': (data) => fm().validateMcp(data),
  'fm.validateSession': (data) => fm().validateSession(data),
  'fm.isRulesDecl': (rules) => fm().isRulesDecl(rules),
  'fm.isMatchDecl': (v) => fm().isMatchDecl(v),
  'fm.toolList': (data) => fm().toolList(data),
  'fm.knownKeys': () => fm().knownKeys(),
  'fm.take': (name, raw) => fm().takeSetting(name, raw),
  'fm.pose': (entry) => fm().poseSettings(entry),
  'fm.form': (name, v, where) => fm().operatorForms()[name](v, where),
  'fm.registry': () => {
    const r = fm().settingRegistry();
    const sources = ['file', 'mcp', 'skill', 'tool', 'session'];
    return Object.fromEntries(Object.keys(r).map((k) => [k, {
      global: r[k].global ? Object.fromEntries(sources.map((s) => [s, r[k].global(s)])) : null,
      framework: r[k].framework, inlineJson: r[k].inlineJson === true, atStart: r[k].atStart,
    }]));
  },
  'fm.constants': () => { const f = fm(); return { MODES: f.MODES, DRIFT_UNITS: f.DRIFT_UNITS, TRIGGERS: f.TRIGGERS, INJECT: f.INJECT, RULE_KEYS: f.RULE_KEYS, WILDCARD: f.WILDCARD, KEY_REMOVE: f.KEY_REMOVE, KEY_AXES: f.KEY_AXES, operators: Object.keys(f.operatorForms()) }; },
  // The exhaustive spec-differential of the `file` source: the Rust side generates the domain
  // (its copy of the test's generators, pinned by `repo.sha256`), Node answers both verdicts.
  'spec.fileMatrix': (rules, gestures) => {
    const engine = load('./src/sources/file.js');
    const spec = load('./src/language-spec.js');
    let e = '';
    let s = '';
    for (const rule of rules) {
      for (const g of gestures) {
        e += engine.matchingDocs([rule], g).length > 0 ? '1' : '0';
        s += spec.injects(rule, g, { maxDepth: 20 }) ? '1' : '0';
      }
    }
    return { engine: e, spec: s };
  },
  // The three other sources' exhaustive domains, same loop order as the Node test.
  'spec.toolMatrix': (fms, names, inputs) => {
    const engine = load('./src/sources/tool.js');
    const spec = load('./src/language-spec.js');
    let e = '';
    let s = '';
    for (const fm of fms) for (const toolName of names) for (const toolInput of inputs) {
      e += engine.matchingDocs([{ doc: 'd.md', fm }], { toolName, toolInput }).length > 0 ? '1' : '0';
      s += spec.toolInjects(fm, { toolName, toolInput }, { maxDepth: 20 }) ? '1' : '0';
    }
    return { engine: e, spec: s };
  },
  'spec.mcpMatrix': (configs, names, inputs) => {
    const engine = load('./src/sources/mcp.js');
    const spec = load('./src/language-spec.js');
    const e = [];
    const s = [];
    for (const config of configs) for (const toolName of names) for (const toolInput of inputs) {
      e.push(engine.matchingDocs(config, { toolName, toolInput }).map((c) => c.doc));
      s.push(spec.mcpCandidates(config, { toolName, toolInput }));
    }
    return { engine: e, spec: s };
  },
  'spec.skillMatrix': (config, entries, names, inputs, cwds) => {
    const engine = load('./src/sources/skill.js');
    const spec = load('./src/language-spec.js');
    let e = '';
    let s = '';
    for (const entry of entries) for (const toolName of names) for (const toolInput of inputs) for (const cwd of cwds) {
      const cfg = { ...config, skills: { s: entry } };
      e += engine.matchingSkills(cfg, { toolName, toolInput, cwd }).length > 0 ? '1' : '0';
      s += spec.skillInjects(entry, { toolName, toolInput, cwd }, cfg, { maxDepth: 20 }) ? '1' : '0';
    }
    return { engine: e, spec: s };
  },
  'tool.matchingDocs': (docs, payload) => load('./src/sources/tool.js').matchingDocs(docs, payload).map((r) => r.doc),
  'mcp.matchingDocs': (config, payload) => load('./src/sources/mcp.js').matchingDocs(config, payload),
  'skill.fn': (name, ...args) => {
    const SKILL_FNS = ['skillRules', 'matchingSkills', 'serverMatches', 'toolMatches', 'skillNameFromDoc', 'pointerBody'];
    if (!SKILL_FNS.includes(name)) throw new Error(`unknown skill function ${JSON.stringify(name)}`);
    const out = load('./src/sources/skill.js')[name](...args);
    return Array.isArray(out) && name !== 'skillRules' ? out.map((r) => r.doc) : out;
  },
  'loader.fn': (name, ...args) => {
    if (!['rulesFromCorpus', 'rulesFromParsed', 'rulesOfDecl'].includes(name)) throw new Error(`unknown loader function ${JSON.stringify(name)}`);
    return load('./src/loader.js')[name](...args);
  },
  // `admits` crosses the wire as a frontmatter key: a doc is admitted when that key is truthy.
  'session.docs': (corpus, admitKey) => load('./src/sources/session.js').sessionDocs(corpus, admitKey == null ? undefined : (data) => !!data[admitKey]),
  // One rule set, many gestures: the selected doc ids per gesture (rules cross the wire once).
  'file.selectBatch': (rules, gestures) => gestures.map((g) => load('./src/sources/file.js').matchingDocs(rules, g).map((r) => r.doc)),
  'budget.fn': (name, ...args) => {
    const BUDGET_FNS = ['plan', 'planFrames', 'frameCapacity', 'fragment', 'baseId', 'chunkPart', 'chunkSuffix', 'orderSegments', 'fingerprint', 'envelopeSize'];
    if (!BUDGET_FNS.includes(name)) throw new Error(`unknown budget function ${JSON.stringify(name)}`);
    return load('./src/budget.js')[name](...args);
  },
  // The gate and its INDEPENDENT model (cadence-spec.js), side by side, through closed lists.
  // A `decide` call's 10th argument (the meter) crosses as `{ sizes, session }`.
  'gate.batch': (calls) => calls.map(([side, name, ...args]) => {
    const GATE_FNS = ['decide', 'modeForDoc', 'thresholdForDoc', 'driftUnitForDoc', 'enforceForDoc', 'categoryForDoc',
      'responseForDoc', 'costForDoc', 'gapForDoc', 'tiersForDoc', 'categoryExcluded', 'excludedTargetsFor', 'docLabel'];
    const SPEC_FNS = ['decide', 'resolve', 'categoryOf', 'categoryExcludedSpec', 'answerFilterOf'];
    const [mod, names] = side === 'gate' ? [load('./src/gate.js'), GATE_FNS] : side === 'spec' ? [load('./src/cadence-spec.js'), SPEC_FNS] : [null, []];
    if (!names.includes(name)) throw new Error(`unknown ${side} function ${JSON.stringify(name)}`);
    // `window` crosses only when the case carries one: absent and `null` are two different meters.
    if (name === 'decide' && args[9]) {
      const meter = { size: fromMap(args[9].sizes), session: args[9].session };
      if ('window' in args[9]) meter.window = args[9].window;
      args[9] = meter;
    }
    return mod[name](...args);
  }),
  // One case, both judges: `[gateName, specName, args, specArgs?]` -> `[engine, model]` (the
  // arguments cross the wire once; the model gets `specArgs` when its signature differs).
  'gate.pairs': (pairs) => pairs.map(([gateName, specName, args, specArgs]) => {
    const one = (side, name, list) => CALLS['gate.batch']([[side, name, ...list]])[0];
    return [one('gate', gateName, args), one('spec', specName, specArgs || args)];
  }),
  // The badge's name: `ctx` is rebuilt from its three fields, exactly as the adapters pass it.
  'badge.label': (injected, labels, emitted, fullDoc) => load('./src/badge-label-pure.js').badgeLabel(injected, { acc: { labels }, emitted, fullDoc }),
  'badge.shortName': (id, labels) => load('./src/badge-label-pure.js').shortName(id, { acc: { labels } }),
  // The in-memory store driven by a sequence of operations (its Maps cannot cross the wire):
  // each step returns the operation's result and the state it leaves, both maps in LRU order.
  'store.replay': (ops) => {
    const m = load('./src/memory-store-pure.js');
    const st = m.createState();
    const STORE_OPS = ['set', 'evict', 'touch', 'adopt', 'purge', 'size', 'keys', 'entries'];
    return ops.map(([op, ...args]) => {
      if (!STORE_OPS.includes(op)) throw new Error(`unknown store operation ${JSON.stringify(op)}`);
      // `adopt` alone takes the persisted list FIRST: `adopt(brut, state, max, maxEphemeral)`.
      const result = op === 'adopt' ? m.adopt(args[0], st, ...args.slice(1)) : m[op](st, ...args);
      return { result, durable: [...st.durable], ephemeral: [...st.ephemeral], bytes: st.ephemeralBytes };
    });
  },
  'store.fn': (name, ...args) => {
    const STORE_FNS = ['key', 'isEphemeral', 'isWriteThrough', 'persistTick', 'shouldFlush', 'weightOf', 'stateStores'];
    if (!STORE_FNS.includes(name)) throw new Error(`unknown store function ${JSON.stringify(name)}`);
    return load('./src/memory-store-pure.js')[name](...args);
  },
  'store.constants': () => {
    const m = load('./src/memory-store-pure.js');
    const e = load('./src/state-eviction-pure.js');
    return { MAX_SCOPES: m.MAX_SCOPES, MAX_EPHEMERAL: m.MAX_EPHEMERAL, MAX_EPHEMERAL_BYTES: m.MAX_EPHEMERAL_BYTES, EPHEMERAL_PREFIX: m.EPHEMERAL_PREFIX,
      PERSIST_EVERY: m.PERSIST_EVERY, DEADLINE_MULTIPLE: e.DEADLINE_MULTIPLE, MAX_DURABLE: e.MAX_DURABLE, durablePrefixes: e.durablePrefixes() };
  },
  // The disk eviction plan, or the named refusal it throws.
  'eviction.batch': (calls) => calls.map(([name, ...args]) => {
    const EVICTION_FNS = ['planEviction', 'classify', 'ageBound'];
    if (!EVICTION_FNS.includes(name)) throw new Error(`unknown eviction function ${JSON.stringify(name)}`);
    try { return { ok: load('./src/state-eviction-pure.js')[name](...args) }; } catch (e) { return { error: e.message }; }
  }),
  // One per-invocation table driven by a sequence of `[fn, ...args]` (the state is passed first);
  // each step returns the result and the table's entries in LRU order.
  'invocations.replay': (table, ops) => {
    const MODULES = { sequencer: './src/frame-sequencer-pure.js', freshness: './src/freshness-scope-pure.js', notice: './src/delivery-notice-pure.js',
      collect: './src/collect-scope-pure.js', split: './src/split-scope-pure.js', carryover: './src/carryover-pure.js' };
    const FNS = ['nextIndex', 'alreadyVerified', 'observe', 'lookup', 'remember', 'isHarvested', 'pendingFor', 'markHarvested', 'takeOver'];
    if (!(table in MODULES)) throw new Error(`unknown invocation table ${JSON.stringify(table)}`);
    const m = load(MODULES[table]);
    const st = m.createState();
    return ops.map(([fn, ...args]) => {
      if (!FNS.includes(fn) || typeof m[fn] !== 'function') throw new Error(`unknown ${table} function ${JSON.stringify(fn)}`);
      const result = m[fn](st, ...args);
      return { result: result === undefined ? null : result, entries: [...st] };
    });
  },
  // The split key's canonical text, hashed with SHA-256 (the Rust digest, decision D22).
  'invocations.splitSignature': (segments, budgetMax, nbFrames) => load('./src/split-scope-pure.js').signature(segments, budgetMax, nbFrames,
    () => { const h = createHash('sha256'); return { update: (s) => h.update(s), digest: () => h.digest('hex') }; }),
  'invocations.fn': (name, ...args) => {
    if (name === 'messageFor') return load('./src/delivery-notice-pure.js').messageFor(...args);
    if (name === 'unserved') return load('./src/carryover-pure.js').unserved(...args);
    throw new Error(`unknown invocations function ${JSON.stringify(name)}`);
  },
  // The journals' pure decisions: log-pure, log-journals-pure or lifecycle-log-pure, any export.
  // The one clock format of every journal and store.
  'date.iso': (ms) => new Date(ms).toISOString(),
  'log.fn': (module, name, ...args) => {
    const modules = { log: './src/log-pure.js', journals: './src/log-journals-pure.js', lifecycle: './src/lifecycle-log-pure.js' };
    if (!Object.hasOwn(modules, module)) throw new Error(`unknown log module ${JSON.stringify(module)}`);
    const v = load(modules[module])[name];
    if (v === undefined) throw new Error(`unknown log export ${JSON.stringify(name)}`);
    return typeof v === 'function' ? v(...args) : v;
  },  // The declared addresses (src/declared-paths-pure.js). `rule` picks path.win32 or path.posix
  // isAbsolute; the config readers are thunks over the given values.
  'paths.declared': (name, o, rule) => {
    const m = load('./src/declared-paths-pure.js');
    const fn = m[name];
    if (typeof fn !== 'function') throw new Error(`unknown declared-paths function ${JSON.stringify(name)}`);
    const path = createRequire(import.meta.url)('node:path');
    if (rule !== 'win32' && rule !== 'posix') throw new Error(`unknown path rule ${JSON.stringify(rule)}`);
    const args = Object.assign({}, o, { isAbsolute: path[rule].isAbsolute });
    args.readConfiguredHttp = () => o.http;
    args.readConfiguredDir = () => o.declared;
    return fn(args);
  },
  'paths.isAbsolute': (rule, text) => {
    if (rule !== 'win32' && rule !== 'posix') throw new Error(`unknown path rule ${JSON.stringify(rule)}`);
    return createRequire(import.meta.url)('node:path')[rule].isAbsolute(text);
  },
  // Node's own path module, either rule: join, normalize or resolve (cwd and env are the oracle's).
  'path.fn': (side, name, ...args) => {
    if (side !== 'win32' && side !== 'posix') throw new Error(`unknown path rule ${JSON.stringify(side)}`);
    if (!['join', 'normalize', 'resolve'].includes(name)) throw new Error(`unknown path function ${JSON.stringify(name)}`);
    return createRequire(import.meta.url)('node:path')[side][name](...args);
  },
  'path.env': (names) => ({ cwd: process.cwd(), vars: Object.fromEntries(names.map((n) => [n, process.env[n]])) }),
  // src/paths.js under a given environment and argv (withEnv).
  'paths.runtime': (name, env, argv, ...args) => withEnv(env, argv, () => {
    const m = load('./src/paths.js');
    if (!Object.hasOwn(m, name)) throw new Error(`unknown paths export ${JSON.stringify(name)}`);
    const v = m[name];
    return typeof v === 'function' ? v(...args) : v;
  }),
  // src/log.js on the real disk under a given environment, a FRESH module each call (its dedup
  // sets and settings cache are module state). Each op is { fn, args }; `opts.now` arrives as the
  // instant to return, `<STATE>` in `opts.file` is the state directory, and an error is rebuilt
  // as an Error without a stack (its first frame is not comparable) or passed as a plain value.
  'log.io': (env, ops) => withEnv(env, ['node'], () => {
    // BOTH modules fresh: a cached lifecycle-log.js would keep the PREVIOUS log.js instance, with
    // its own refusal set (measured: a refusal said twice in one file).
    const req = createRequire(join(repo, 'package.json'));
    for (const m of ['./src/log.js', './src/lifecycle-log.js']) delete req.cache[req.resolve(m)];
    const log = load('./src/log.js');
    const lifecycle = load('./src/lifecycle-log.js');
    const fixOpts = (o) => {
      if (o === undefined || o === null) return o;
      const out = { ...o };
      if (typeof o.now === 'string') out.now = () => o.now;
      if (typeof o.file === 'string') out.file = o.file.replace('<STATE>', process.env.CTXROUTE_STATE_DIR);
      return out;
    };
    const asError = (e) => {
      if (e === null || typeof e !== 'object' || !Object.hasOwn(e, 'message')) return e;
      const err = new Error(e.message);
      if (e.code !== undefined) err.code = e.code;
      err.stack = undefined;
      return err;
    };
    return ops.map(({ fn, args }) => {
      switch (fn) {
        case 'pid': return process.pid;
        case 'settings': return log.settings();
        case 'enabled': return log.enabled(...args);
        case 'journalPath': return log.journalPath(...args);
        case 'write': return log.write(args[0], args[1], args[2], fixOpts(args[3]));
        case 'hookError': return log.hookError(args[0], asError(args[1]));
        case 'daemonError': return log.daemonError(args[0], asError(args[1]));
        case 'record': return lifecycle.record(args[0], args[1], fixOpts(args[2]));
        default: throw new Error(`unknown log op ${JSON.stringify(fn)}`);
      }
    });
  }),  // The state stores on the real disk (session-store, store-resolve, memory-store, turn-core,
  // state-eviction), fresh modules each call. `<STATE>` in a string argument is the state
  // directory; memory stores are named within the call and never hook process exit; a throw is
  // answered as { error }.
  'store.io': (env, ops) => withEnv(env, ['node'], () => {
    const req = createRequire(join(repo, 'package.json'));
    for (const m of ['./src/log.js', './src/lifecycle-log.js', './src/session-store.js', './src/store-resolve.js', './src/memory-store.js', './src/state-eviction.js']) delete req.cache[req.resolve(m)];
    const disk = load('./src/session-store.js');
    const resolve = load('./src/store-resolve.js');
    const turn = load('./src/turn-core.js');
    const eviction = load('./src/state-eviction.js');
    const memory = load('./src/memory-store.js');
    const state = process.env.CTXROUTE_STATE_DIR;
    const fix = (v) => (typeof v === 'string' ? v.replace('<STATE>', state) : v);
    const mems = {};
    const run = (fn, a) => {
      switch (fn) {
        case 'pid': return process.pid;
        case 'storeFile': return disk.storeFile(a[0], a[1]);
        case 'loadState': return disk.loadState(a[0], a[1]);
        case 'saveState': disk.saveState(a[0], a[1], a[2]); return null;
        case 'purgeByPrefix': return disk.purgeByPrefix(a[0], a[1]);
        case 'docLockDir': return resolve.docLockDir(a[0]);
        case 'turnLockDir': return resolve.turnLockDir(a[0]);
        case 'lockDirForKey': return resolve.lockDirForKey(a[0]);
        case 'resolve': {
          const r = resolve.resolveStore(a[0] === null ? undefined : { backend: a[0] });
          const kind = r.store === disk ? 'disk' : r.store === resolve.STATE_ABSENT ? 'none' : 'memory';
          const locked = r.withLock(join(state, '.lock-probe'), () => 'ran', { fallback: 'fallback' });
          return { kind, locked };
        }
        case 'bumpDisk': return turn.bump(disk, a[0], a[1]);
        case 'memNew': mems[a[0]] = memory.createMemoryStore({ snapshotPath: a[1] === null ? null : fix(a[1]), durableStore: a[2] ? disk : null, onExit: () => () => {} }); return null;
        case 'memLoad': return mems[a[0]].loadState(a[1], a[2]);
        case 'memSave': mems[a[0]].saveState(a[1], a[2], a[3]); return null;
        case 'memPurge': return mems[a[0]].purge(a[1]);
        case 'memFlush': return mems[a[0]].flush();
        case 'memRestore': return mems[a[0]].restore();
        case 'memSize': return mems[a[0]].size();
        case 'memScopes': return mems[a[0]].scopes();
        case 'bumpMem': return turn.bump(mems[a[0]], a[1], a[2]);
        case 'sweep': return eviction.sweep({ dir: fix(a[0]), now: a[1], maxAgeMs: a[2] });
        default: throw new Error(`unknown store op ${JSON.stringify(fn)}`);
      }
    };
    return ops.map(({ fn, args }) => {
      try { return run(fn, args || []); } catch (e) { return { error: e.message }; }
    });
  }),
  // src/corpus.js and its cache over the real disk under `root`, with a SCRIPTED watch: `fire`
  // calls the callbacks of the open watchers of one directory, `failWatch` makes watch() throw
  // for it. Paths in and out carry `<ROOT>`; a throw is answered as { error: code or message }.
  'corpus.io': (root, ops) => {
    const req = createRequire(join(repo, 'package.json'));
    for (const m of ['./src/corpus.js', './src/corpus-cache.js']) delete req.cache[req.resolve(m)];
    const corpus = load('./src/corpus.js');
    const fs = req('node:fs');
    const sep = req('node:path').sep;
    const fix = (v) => (typeof v === 'string' ? v.split('<ROOT>').join(root).split('<SEP>').join(sep) : v);
    const watchers = [];
    const failing = new Set();
    const watch = (dir, cb) => {
      if (failing.has(dir)) throw new Error('watch refused');
      const w = { dir, cb, open: true, close() { this.open = false; } };
      watchers.push(w);
      return w;
    };
    const run = (fn, a) => {
      switch (fn) {
        case 'enable': corpus.enableCache(watch, a[0], a[1], a[2]); return null;
        case 'disable': corpus.disableCache(); return null;
        case 'read': return corpus.readCorpus(fix(a[0]), a[1]);
        case 'readDirs': { const d = []; const c = corpus.readCorpus(fix(a[0]), a[1], d); return { c, d }; }
        case 'readDoc': return corpus.readDoc(fix(a[0]));
        case 'fire': for (const w of watchers.filter((x) => x.open && x.dir === fix(a[0]))) w.cb(); return null;
        case 'failWatch': failing.add(fix(a[0])); return null;
        case 'write': fs.writeFileSync(fix(a[0]), a[1]); return null;
        case 'counts': return [corpus.cacheSize(), corpus.cachedFiles(), corpus.cachedWatchers()];
        case 'open': return watchers.filter((w) => w.open).map((w) => w.dir);
        default: throw new Error(`unknown corpus op ${JSON.stringify(fn)}`);
      }
    };
    const out = ops.map(({ fn, args }) => {
      try { return run(fn, args || []); } catch (e) { return { error: e.code || e.message }; }
    });
    const esc = JSON.stringify(root).slice(1, -1);
    return JSON.parse(JSON.stringify(out).split(esc).join('<ROOT>'));
  },
  // src/kernel-endpoint.js under a given environment; `vars` sets os.tmpdir()'s own variables
  // (TEMP, TMP, TMPDIR, SystemRoot, windir) for the call only. Answers the address, os.tmpdir()
  // and the two pure helpers, or { error } when paths.stateDir() refuses.
  'kernel.endpoint': (env, vars, opts, probes) => withEnv(env, ['node'], () => {
    const OWN = ['TEMP', 'TMP', 'TMPDIR', 'SystemRoot', 'windir'];
    const saved = Object.fromEntries(OWN.map((k) => [k, process.env[k]]));
    try {
      for (const k of OWN) { if (Object.hasOwn(vars, k)) process.env[k] = vars[k]; else delete process.env[k]; }
      const m = load('./src/kernel-endpoint.js');
      let address;
      try { address = m.endpoint(opts); } catch (e) { address = { error: e.message }; }
      return { address, tmpdir: req0('node:os').tmpdir(), leaves: probes.map((p) => m.leavesFilesystemEntry(p)), kernel: probes.map((p) => m.kernelAddress(p)) };
    } finally {
      for (const k of OWN) { if (saved[k] === undefined) delete process.env[k]; else process.env[k] = saved[k]; }
    }
  }),
  // src/kernel-bind.js over a SCRIPTED server: `listens` are the outcomes of successive listen()
  // calls (null = listening, else an errno code), `alive` the probe's answer, `unlink` the code
  // the unlink throws (null = it succeeds). Answers every call made, in order, and the verdict.
  'kernel.bind': (platform, address, listens, alive, unlink) => {
    const { EventEmitter } = req0('node:events');
    const calls = [];
    let verdict = null;
    const server = new EventEmitter();
    server.listen = (p, cb) => {
      calls.push(['listen', p]);
      const code = listens.shift();
      if (code === null || code === undefined) cb();
      else server.emit('error', Object.assign(new Error(code), { code }));
    };
    const fail = (code) => { const e = new Error(code); if (code !== 'NOCODE') e.code = code; throw e; };
    load('./src/kernel-bind.js').bind(server, address,
      () => { verdict = { listening: true }; },
      (err) => { verdict = { error: err.code, rendezvous: err.rendezvous ?? null, unlinkCode: err.unlinkCode === undefined ? 'absent' : err.unlinkCode }; },
      { platform, probe: (p, done) => { calls.push(['probe', p]); done(alive); }, unlink: (p) => { calls.push(['unlink', p]); if (unlink !== null) fail(unlink); } });
    return { calls, verdict };
  },
  // src/collect-core.js over the real disk under a given environment, FRESH modules: for each
  // case { payload, fullDoc, emitted }, the accumulator (or { error } when the collection
  // throws) and every adapter's badge for the docs it owns. Answers also the `hook` field of
  // every journal line the collection wrote.
  'collect.io': (env, config, cases) => withEnv(env, ['node'], () => {
    const req = createRequire(join(repo, 'package.json'));
    for (const m of ['./src/collect-core.js', './src/source-adapters.js', './src/log.js', './src/corpus.js']) delete req.cache[req.resolve(m)];
    const core = load('./src/collect-core.js');
    const { ADAPTERS } = load('./src/source-adapters.js');
    const out = cases.map(({ payload, fullDoc, emitted }) => {
      let acc;
      try { acc = core.collectAll(config, payload); } catch (e) { return { error: e.message }; }
      const messages = {};
      for (const a of ADAPTERS) {
        const injected = acc.matched.filter((d) => acc.owner[d] === a.id);
        if (injected.length > 0) {
          try { messages[a.id] = a.message(injected, { fullDoc, config, acc, emitted }); } catch (e) { messages[a.id] = { error: e.message }; }
        }
      }
      return { acc, messages };
    });
    const fs = req('node:fs');
    const journal = join(env.CTXROUTE_STATE_DIR, 'ctxroute-hooks.log');
    const hooks = fs.existsSync(journal) ? fs.readFileSync(journal, 'utf8').split('\n').filter(Boolean).map((l) => (/\bhook=(\S+)/.exec(l) || [null, null])[1]) : [];
    return { out, hooks, loaded: core.loadConfig() };
  }),
  // collect-core.volumeWatched over the real disk under a given environment, FRESH modules:
  // one boolean per config ("ERR" when it throws).
  'collect.volumeWatched': (env, configs) => withEnv(env, ['node'], () => {
    const req = createRequire(join(repo, 'package.json'));
    for (const m of ['./src/collect-core.js', './src/corpus.js']) delete req.cache[req.resolve(m)];
    const core = load('./src/collect-core.js');
    return configs.map((c) => { try { return core.volumeWatched(c); } catch { return 'ERR'; } });
  }),
  // src/emission-core.js over the real disk store under a given environment, FRESH modules.
  // Ops: { fn: 'emit', fresh, budgetMax, nbFrames, index, scopeId, carried } | { fn: 'queue',
  // scopeId } | { fn: 'count', scopeId } | { fn: 'save', scopeId, value } (raw state written
  // through the store, to feed the readers malformed shapes).
  'emission.io': (env, ops) => withEnv(env, ['node'], () => {
    const req = createRequire(join(repo, 'package.json'));
    for (const m of ['./src/emission-core.js', './src/session-store.js', './src/log.js']) delete req.cache[req.resolve(m)];
    const em = load('./src/emission-core.js');
    const store = load('./src/session-store.js');
    return ops.map((op) => {
      switch (op.fn) {
        case 'emit': return em.emit({ fresh: op.fresh, budgetMax: op.budgetMax, nbFrames: op.nbFrames, index: op.index, scopeId: op.scopeId, carried: op.carried });
        case 'queue': return em.loadQueue(op.scopeId);
        case 'count': return em.emissionCount(op.scopeId);
        case 'save': store.saveState(em.REMAINDER_PREFIX, op.scopeId, op.value); return null;
        default: throw new Error(`unknown emission op ${op.fn}`);
      }
    });
  }),
  // src/pretool-core.js over the real disk under a given environment, FRESH modules, the lock
  // timeout forced to `lockMs`. Ops: { data, opts, frames } runs frames 1..N of one invocation
  // (`opts.pending` = the owed list, `onHarvested` recorded) and answers every frame's emit
  // ([decision, fullDoc, systemMessage] or null); { busy: scope } / { free: scope } hold or
  // release the doc lock with a LIVING holder; { save: [prefix, scope, value] } writes a state. Answers also the hooks journal's event names.
  'pretool.run': (env, lockMs, ops) => withEnv(env, ['node'], () => {
    const savedLock = process.env.CTXROUTE_LOCK_TIMEOUT_MS;
    process.env.CTXROUTE_LOCK_TIMEOUT_MS = String(lockMs);
    try {
      const req = createRequire(join(repo, 'package.json'));
      for (const k of Object.keys(req.cache)) if (k.includes(`${join(repo, 'src')}`)) delete req.cache[k];
      const core = load('./src/pretool-core.js');
      const { docLockDir } = load('./src/store-resolve.js');
      const fs = req('node:fs');
      const out = ops.map((op) => {
        if (op.busy) { const d = docLockDir(op.busy); fs.mkdirSync(d, { recursive: true }); fs.writeFileSync(join(d, 'holder'), String(process.pid)); return null; }
        if (op.save) { load('./src/session-store.js').saveState(...op.save); return null; }
        if (op.free) { fs.rmSync(docLockDir(op.free), { recursive: true, force: true }); return null; }
        const harvested = [];
        const frames = [];
        for (let k = 1; k <= op.frames; k++) {
          let got = null;
          const opts = { ...op.opts, frame: k, pending: () => op.opts.pending || [], onHarvested: (id) => harvested.push(id) };
          core.run(op.data, (d, doc, msg) => { got = [d, doc, msg]; }, opts);
          frames.push(got);
        }
        return { frames, harvested };
      });
      const journal = join(env.CTXROUTE_STATE_DIR, 'ctxroute-hooks.log');
      const events = fs.existsSync(journal) ? fs.readFileSync(journal, 'utf8').split('\n').filter(Boolean).map((l) => l.split(' ').find((w) => w.startsWith('event=')) || l.split(' ')[1]) : [];
      return { out, events };
    } finally {
      if (savedLock === undefined) delete process.env.CTXROUTE_LOCK_TIMEOUT_MS; else process.env.CTXROUTE_LOCK_TIMEOUT_MS = savedLock;
    }
  }),
  // src/guard-core.js over the real disk under a given environment, FRESH modules: one `run`
  // per list of written paths, the verdict or null, then the hooks journal's lines without
  // their timestamp and from the first t= or pid= on (a stack place and a process id).
  'guard.run': (env, lists) => withEnv(env, ['node'], () => {
    const req = createRequire(join(repo, 'package.json'));
    for (const k of Object.keys(req.cache)) if (k.includes(`${join(repo, 'src')}`)) delete req.cache[k];
    const guard = load('./src/guard-core.js');
    const out = lists.map((list) => guard.run(list) ?? null);
    const fs = req('node:fs');
    const journal = join(env.CTXROUTE_STATE_DIR, 'ctxroute-hooks.log');
    const lines = fs.existsSync(journal) ? fs.readFileSync(journal, 'utf8').split('\n').filter(Boolean).map((l) => l.slice(l.indexOf(' ') + 1).split(/ (?:at|pid)=/)[0]) : [];
    return { out, lines };
  }),
  // A scripted Node HTTP server on a kernel address, to judge the two clients of the state
  // owner against the same peer. `http.serve(address)` listens; `http.next(behaviour)` sets how
  // the NEXT request is answered ({ status, body } | { chunks } | { cut } | { hangup });
  // `http.received()` answers and clears what the server saw; `http.close()` stops it.
  // `client.request(env, route, payload, socketPath)` runs src/hooks/state-client.js under env.
  'http.serve': (address) => new Promise((resolve, reject) => {
    const http = createRequire(join(repo, 'package.json'))('node:http');
    httpPeer.received = [];
    httpPeer.server = http.createServer((req, res) => {
      let body = '';
      req.setEncoding('utf8');
      req.on('data', (c) => { body += c; });
      req.on('end', () => {
        httpPeer.received.push({ method: req.method, url: req.url, type: req.headers['content-type'] ?? null, length: req.headers['content-length'] ?? null, body });
        const b = httpPeer.next || {};
        if (b.hangup) { req.socket.destroy(); return; }
        if (b.cut) { res.writeHead(200, { 'content-length': 100 }); res.write(b.cut); setImmediate(() => res.socket.destroy()); return; }
        if (b.chunks) { res.writeHead(b.status || 200); for (const c of b.chunks) res.write(c); res.end(); return; }
        res.statusCode = b.status || 200;
        res.end(b.body ?? '');
      });
    });
    httpPeer.server.on('error', reject);
    httpPeer.server.listen(address, () => resolve(null));
  }),
  'http.next': (behaviour) => { httpPeer.next = behaviour; return null; },
  'http.received': () => { const r = httpPeer.received; httpPeer.received = []; return r; },
  'http.close': () => new Promise((resolve) => { httpPeer.server.close(() => resolve(null)); }),
  'client.request': (env, route, payload, socketPath) => withEnv(env, ['node'], () => {
    const req = createRequire(join(repo, 'package.json'));
    for (const k of Object.keys(req.cache)) if (k.includes(`${join(repo, 'src')}`)) delete req.cache[k];
    const { request } = load('./src/hooks/state-client.js');
    return new Promise((resolve) => request(route, payload, { socketPath }, (response, error) => resolve({ response, code: error ? (error.code ?? null) : null })));
  }),
  // `daemon-ensure.ensure` with a SCRIPTED runner, never the real scheduler: `script.runs` answers
  // each run in order (an answer object, or 'throw'), `script.refused` answers the kernel probe
  // (true | false | null | 'throw'). Answers `{ result, calls }`, every call the hook made.
  'ensure.run': async (platform, script) => {
    const calls = [];
    const runs = [...script.runs];
    const run = (file, args, opts) => {
      calls.push({ file, args, capture: opts.encoding === 'utf8' });
      const step = runs.shift();
      if (step === 'throw' || step === undefined) throw new Error('scripted run failure');
      return step;
    };
    const refused = async () => {
      calls.push('probe');
      if (script.refused === 'throw') throw new Error('scripted probe failure');
      return script.refused;
    };
    const { ensure } = load('./src/hooks/daemon-ensure.js');
    const result = await ensure(platform, run, refused);
    return { result, calls };
  },
  'canary.fn': (name, ...args) => load('./src/canary.js')[name](...args),
  'canary.constants': () => { const c = load('./src/canary.js'); return { threshold: c.EMISSIONS_THRESHOLD, window: c.BYTE_WINDOW, mark: c.INJECTION_MARK }; },
  'ensure.probe': (host, port) => load('./src/hooks/daemon-ensure.js').kernelRefuses({ host, port }),
  'regex.gitdir': (text) => {
    const m = /^\s*gitdir:\s*(.+?)\s*$/m.exec(text);
    return m ? m[1] : null;
  },  'paths.constants': () => {
    const m = load('./src/declared-paths-pure.js');
    return Object.fromEntries(Object.entries(m).filter(([, v]) => typeof v !== 'function'));
  },  // The fleet audits: lint, collisions, docfacts or scope-reach-pure, any export by name.
  'lint.fn': (module, name, ...args) => {
    const modules = { lint: './src/lint.js', collisions: './src/collisions.js', docfacts: './src/docfacts.js', reach: './src/scope-reach-pure.js' };
    if (!Object.hasOwn(modules, module)) throw new Error(`unknown lint module ${JSON.stringify(module)}`);
    const fn = load(modules[module])[name];
    if (typeof fn !== 'function') throw new Error(`unknown lint function ${JSON.stringify(name)}`);
    return fn(...args);
  },  // The doctor's pure decisions: deploy-pure, doctor-wiring-pure or harness-conformance by name.
  'doctor.fn': (module, name, ...args) => {
    const modules = { deploy: './src/deploy-pure.js', wiring: './src/doctor-wiring-pure.js', conformance: './src/harness-conformance.js' };
    if (!Object.hasOwn(modules, module)) throw new Error(`unknown doctor module ${JSON.stringify(module)}`);
    const fn = load(modules[module])[name];
    if (typeof fn !== 'function') throw new Error(`unknown doctor function ${JSON.stringify(name)}`);
    return fn(...args);
  },
  // deployedArgument with the path rules of one platform, named (never the host's by accident).
  'doctor.deployedArgument': (argv, platform) => {
    const path = createRequire(import.meta.url)('node:path')[platform];
    return load('./src/doctor-wiring-pure.js').deployedArgument({ argv, isAbsolute: path.isAbsolute });
  },
  // readSettingsThrough over a scripted filesystem: each read answers the next outcome
  // ({ ok } or { code, name, message }), and the reader gives up after `giveUpAt` signals.
  'doctor.readThrough': (settingsPath, outcomes, giveUpAt) => {
    let reads = 0;
    let signals = 0;
    const lire = () => {
      const o = outcomes[Math.min(reads, outcomes.length - 1)];
      reads += 1;
      if (Object.hasOwn(o, 'ok')) return o.ok;
      const e = new Error(o.message);
      if (o.code !== undefined) e.code = o.code;
      if (o.name !== undefined) e.name = o.name;
      throw e;
    };
    const nextSignal = async () => { signals += 1; };
    return load('./src/doctor-wiring-pure.js').readSettingsThrough(lire, settingsPath, nextSignal, () => signals >= giveUpAt);
  },  // The wiring generator: wiring-plan or wiring-dialect, any exported function by name.
  'wiring.fn': (module, name, ...args) => {
    if (!['plan', 'dialect'].includes(module)) throw new Error(`unknown wiring module ${JSON.stringify(module)}`);
    const fn = load(`./src/wiring-${module}.js`)[name];
    if (typeof fn !== 'function') throw new Error(`unknown wiring function ${JSON.stringify(name)}`);
    return fn(...args);
  },  // The wrapUp decision: any exported function by name, and its constants.
  'wrapup.fn': (name, ...args) => {
    const fn = load('./src/wrap-up-pure.js')[name];
    if (typeof fn !== 'function') throw new Error(`unknown wrapup function ${JSON.stringify(name)}`);
    return fn(...args);
  },
  'wrapup.constants': () => {
    const w = load('./src/wrap-up-pure.js');
    return { SILENT_SENSOR_TURNS: w.SILENT_SENSOR_TURNS, MAX_REPORTS: w.MAX_REPORTS, MAX_TOUCHED: w.MAX_TOUCHED,
      JUDGE_CONTRACT_VERSION: w.JUDGE_CONTRACT_VERSION, MAX_JUDGE_TIMEOUT_SECONDS: w.MAX_JUDGE_TIMEOUT_SECONDS, DEFAULTS: { ...w.DEFAULTS } };
  },  // The daemon's pure decisions: a closed list of modules, any exported function by name.
  'daemon.fn': (module, name, ...args) => {
    const modules = ['lifecycle', 'backlog-ceiling', 'http2-preface', 'worker-pool', 'stale-code'];
    if (!modules.includes(module)) throw new Error(`unknown daemon module ${JSON.stringify(module)}`);
    const fn = load(`./src/${module}-pure.js`)[name];
    if (typeof fn !== 'function') throw new Error(`unknown daemon function ${JSON.stringify(name)}`);
    return fn(...args);
  },  // The snapshot: tables cross as entry lists and are rebuilt as Maps on this side.
  'invocations.snapshot': (op, a, b) => {
    const s = load('./src/invocation-snapshot-pure.js');
    const maps = (t) => Object.fromEntries(s.TABLES.map((name) => [name, new Map((t && t[name]) || [])]));
    const lists = (t) => Object.fromEntries(s.TABLES.map((name) => [name, [...t[name]]]));
    if (op === 'encode') return s.encode(maps(a));
    if (op === 'decode') return lists(s.decode(a));
    if (op === 'adopt') { const live = maps(a); const n = s.adopt(live, s.decode(b)); return { n, live: lists(live) }; }
    throw new Error(`unknown snapshot operation ${JSON.stringify(op)}`);
  },
  'budget.constants': () => { const b = load('./src/budget.js'); return { DEFAULT_BUDGET: b.DEFAULT_BUDGET, MARKER_SIZE: b.MARKER_SIZE }; },
  'file.matchingDocs': (rules, payload) => load('./src/sources/file.js').matchingDocs(rules, payload),
  'file.fn': (name, ...args) => {
    const FILE_FNS = ['inheritFilters', 'composerKeys', 'composerKeysParAxe', 'keyDecision', 'norm', 'extractFilePaths', 'shouldSkip', 'filtersRefuse', 'scopeGroups', 'bashCandidates', 'textValues'];
    if (!FILE_FNS.includes(name)) throw new Error(`unknown file function ${JSON.stringify(name)}`);
    const out = load('./src/sources/file.js')[name](...args);
    return out && typeof out.guard === 'function' ? { adjusted: out.adjusted, banned: out.banned, additions: out.additions, decl: out.decl } : out;
  },
  'response.values': (response) => load('./src/response-pure.js').responseValues(response),
  'response.refuses': (filter, response) => load('./src/response-pure.js').responseRefuses(filter, response),
  'repo.sha256': (rel) => createHash('sha256').update(readFileSync(join(repo, rel))).digest('hex'),
  'js.ops': (v, key) => ({ truthy: !!v, string: String(v), number: Number(v), isInteger: Number.isInteger(v), prop: v == null ? undefined : v[key] }),
  // Every ordered pair of the list, row-major: Math.sign of localeCompare (Intl default locale).
  'js.localeCompare': (list) => list.flatMap((a) => list.map((b) => Math.sign(a.localeCompare(b)))),
  'js.protoKeys': () => Object.getOwnPropertyNames(Object.prototype),
  'js.eq': (a, b) => ({ strict: a === b, includes: [a].includes(b) }),
  echo: (...args) => args,
  'node.version': () => process.version,
  'cost.formError': (v, word) => cost().formError(v, word),
  'cost.crossed': (level, reading) => cost().crossed(level, reading),
  'cost.delivers': (delivered, awake) => cost().delivers(delivered, awake),
  'cost.watched': (config, decls) => cost().watched(config, decls),
  'cost.report': (reading, docs, sizes, labels) => cost().report(reading, docs, fromMap(sizes), labels),
  'cost.percent': (v) => cost().percent(v),
  'cost.shareOf': (chars, windowChars) => cost().shareOf(chars, windowChars),
  'cost.gapFormError': (v) => cost().gapFormError(v),
  'cost.gapMet': (gap, since, windowChars) => cost().gapMet(gap, since, windowChars),
  'cost.activeTier': (tiers, share) => cost().activeTier(tiers, share),
};

function encode(v) {
  if (v === undefined) return { $u: 1 };
  if (typeof v === 'number') {
    if (Number.isNaN(v)) return { $n: 'NaN' };
    if (v === Infinity) return { $n: 'Infinity' };
    if (v === -Infinity) return { $n: '-Infinity' };
    if (Object.is(v, -0)) return { $n: '-0' };
    return v;
  }
  if (v instanceof Map) return { $map: [...v].map(([k, x]) => [encode(k), encode(x)]) };
  if (v instanceof Set) return { $set: [...v].map(encode) };
  if (Array.isArray(v)) return v.map(encode);
  if (v && typeof v === 'object') {
    const keys = Object.keys(v);
    if (keys.some((k) => k.startsWith('$'))) return { $obj: keys.map((k) => [k, encode(v[k])]) };
    return Object.fromEntries(keys.map((k) => [k, encode(v[k])]));
  }
  return v;
}

function decode(v) {
  if (Array.isArray(v)) return v.map(decode);
  if (v && typeof v === 'object') {
    if ('$u' in v) return undefined;
    if ('$n' in v) return v.$n === '-0' ? -0 : Number(v.$n);
    if ('$map' in v) return new Map(v.$map.map(([k, x]) => [decode(k), decode(x)]));
    if ('$set' in v) return new Set(v.$set.map(decode));
    if ('$obj' in v) return Object.fromEntries(v.$obj.map(([k, x]) => [k, decode(x)]));
    return Object.fromEntries(Object.keys(v).map((k) => [k, decode(v[k])]));
  }
  return v;
}

// The scripted HTTP peer of 'http.serve' (one per oracle process).
const httpPeer = { server: null, next: null, received: [] };

const lines = createInterface({ input: process.stdin });
lines.on('line', (line) => {
  let id = null;
  try {
    const req = JSON.parse(line);
    id = req.id;
    const fn = Object.hasOwn(CALLS, req.call) ? CALLS[req.call] : null;
    if (!fn) throw new Error(`unknown call ${JSON.stringify(req.call)} (the table is closed)`);
    const result = fn(...decode(req.args));
    // An async decision answers when it settles; the Rust side waits for each answer before it
    // sends the next request, so answers never interleave.
    if (result && typeof result.then === 'function') {
      const answerId = id;
      result.then(
        (v) => process.stdout.write(`${JSON.stringify({ id: answerId, ok: encode(v) })}\n`),
        (err) => process.stdout.write(`${JSON.stringify({ id: answerId, err: String(err && err.message) })}\n`),
      );
      return;
    }
    process.stdout.write(`${JSON.stringify({ id, ok: encode(result) })}\n`);
  } catch (err) {
    process.stdout.write(`${JSON.stringify({ id, err: String(err && err.message) })}\n`);
  }
});
