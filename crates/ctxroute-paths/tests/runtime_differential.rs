//! `src/paths.js` and ours agree on a real disk: a throwaway tree holds config files (valid,
//! relative, broken, an array, an OS-conventional one), repositories and worktrees; both sides
//! read it under the same environment and argv, Node through the oracle (variables set for the
//! call only), Rust through an injected `Host`. Every accessor is compared, refusals by message.
//! Declared out of the grid (D28): an unset home variable, where Node asks the OS account
//! database and `Host::system` refuses by name.

use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

use ctxroute_jsvalue::{JsStr, JsValue, object};
use ctxroute_oracle::testkit::{Judge, case};
use ctxroute_paths::runtime::{self as rt, Host};

fn s(t: &str) -> JsValue {
    JsValue::from(t)
}

struct Tree(PathBuf);

impl Tree {
    fn new() -> Tree {
        let dir = std::env::temp_dir().join(format!("ctxroute-paths-rt-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("tmp");
        Tree(dir)
    }
    fn at(&self, rel: &str) -> String {
        self.0.join(rel).to_string_lossy().into_owned()
    }
    fn write(&self, rel: &str, text: &str) {
        let p = self.0.join(rel);
        fs::create_dir_all(p.parent().expect("parent")).expect("mkdir");
        fs::write(p, text).expect("write");
    }
}

impl Drop for Tree {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn read(p: &JsStr) -> Option<String> {
    fs::read(p.to_utf8_lossy()).ok().map(|b| String::from_utf8_lossy(&b).into_owned())
}

fn is_dir(p: &JsStr) -> Option<bool> {
    fs::metadata(p.to_utf8_lossy()).ok().map(|m| m.is_dir())
}

fn str_or_err(r: Result<JsStr, String>) -> Result<JsValue, String> {
    r.map(JsValue::String)
}

/// Compares every accessor of one environment.
fn compare(j: &mut Judge, env: &BTreeMap<&str, String>, argv: &[&str], root: &JsStr, cwd: &JsStr, starts: &[Option<String>]) {
    let env_fn = |n: &str| env.get(n).cloned();
    let home = env.get(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).cloned().unwrap_or_default();
    let h = Host { env: &env_fn, argv: argv.iter().map(|a| s(a)).collect(), home: home.as_str().into(), root: root.clone(), cwd: cwd.clone(), platform: rt::node_platform().into(), read: &read, is_dir: &is_dir };
    let env_value = object(env.iter().map(|(k, v)| (*k, s(v))).collect());
    let argv_value = JsValue::Array(argv.iter().map(|a| s(a)).collect());
    let call = |j: &mut Judge, name: &str, extra: Vec<JsValue>, mine: Result<JsValue, String>| {
        let mut args = vec![s(name), env_value.clone(), argv_value.clone()];
        args.extend(extra);
        j.check("paths.runtime", name, args, mine);
    };
    let endpoint = |e: ctxroute_paths::declared::Endpoint| object(vec![("host", JsValue::String(e.host)), ("port", JsValue::Number(e.port)), ("listeners", e.listeners.map_or(JsValue::Undefined, JsValue::Number))]);
    call(j, "configPath", vec![], str_or_err(rt::config_path(&h)));
    call(j, "conventionalConfigPath", vec![], str_or_err(rt::conventional_config_path(&h)));
    call(j, "docsDir", vec![], str_or_err(rt::docs_dir(&h)));
    call(j, "stateDir", vec![], str_or_err(rt::state_dir(&h)));
    call(j, "sessionDocsDir", vec![], str_or_err(rt::session_docs_dir(&h)));
    call(j, "httpEndpoint", vec![], rt::http_endpoint(&h).map(endpoint));
    let listen = rt::http_listen_endpoints(&h).map(|l| JsValue::Array(l.into_iter().map(|(host, port)| object(vec![("host", JsValue::String(host)), ("port", JsValue::Number(port))])).collect()));
    call(j, "httpListenEndpoints", vec![], listen);
    call(j, "httpWorkers", vec![], Ok(rt::http_workers(&h).unwrap_or(JsValue::Null)));
    let (lifecycle, idle) = rt::http_lifecycle(&h);
    call(j, "httpLifecycle", vec![], Ok(object(vec![("lifecycle", lifecycle), ("idleSeconds", idle)])));
    call(j, "fleetHooksDir", vec![], Ok(JsValue::String(rt::fleet_hooks_dir(&h))));
    call(j, "fileDocsDir", vec![], Ok(JsValue::String(rt::file_docs_dir(&h))));
    call(j, "transcriptsDir", vec![], Ok(JsValue::String(rt::transcripts_dir(&h))));
    call(j, "skillsDir", vec![], Ok(JsValue::String(rt::skills_dir(&h))));
    call(j, "secretsDir", vec![], Ok(JsValue::String(rt::secrets_dir(&h))));
    for start in starts {
        let arg = start.as_deref().map_or(JsValue::Undefined, s);
        let st = start.as_deref().map(JsStr::from);
        call(j, "gitCommonDir", vec![arg.clone()], str_or_err(rt::git_common_dir(&h, st.as_ref())));
        call(j, "planPath", vec![arg.clone()], str_or_err(rt::plan_path(&h, st.as_ref())));
        call(j, "archivePath", vec![arg], str_or_err(rt::archive_path(&h, st.as_ref())));
    }
}

#[test]
fn runtime_addresses_equal_node() {
    let mut j = Judge::spawn();
    let t = Tree::new();
    let root = JsStr::from(std::env::var("CTXROUTE_NODE_ORACLE").expect("oracle").as_str());
    let cwd = j.oracle.call("path.env", &[case("[]")]).expect("env").field("cwd").as_str().expect("cwd").clone();
    t.write("cfg/full.json", "{\"stateDir\":\"/abs/state\",\"docsDir\":\"C:\\\\abs\\\\docs\",\"sessionDocsDir\":\"\",\"http\":{\"host\":\"localhost\",\"port\":9000,\"listeners\":2,\"workers\":3,\"lifecycle\":\"login\",\"idleSeconds\":60}}");
    t.write("cfg/relative.json", "{\"stateDir\":\"rel/state\",\"http\":{\"host\":\"0.0.0.0\"}}");
    t.write("cfg/broken.json", "{\"stateDir\":");
    t.write("cfg/array.json", "[1,2]");
    t.write("cfg/bom.json", "\u{feff}{\"stateDir\":\"/bom\"}");
    t.write("cfg/http-array.json", "{\"http\":[1],\"docsDir\":7}");
    t.write("appdata/ctxroute/ctxroute-config.json", "{\"stateDir\":\"/conventional\"}");
    // macOS reads its conventional config under the home, never APPDATA/XDG: without this file the
    // `appdata` scenario answered like `bare` there and the stateDir floor saw 4 answers (2026-11-27).
    t.write("home/Library/Application Support/ctxroute/ctxroute-config.json", "{\"stateDir\":\"/conventional\"}");
    t.write("repo/.git/HEAD", "ref: refs/heads/master\n");
    t.write("repo/.git/worktrees/wt/commondir", "../..\n");
    t.write("wt/.git", "  \n gitdir: ../repo/.git/worktrees/wt  \n");
    t.write("nogitdir/.git", "nothing here\n");
    t.write("nocommon/.git", "gitdir: ../repo/.git/worktrees/none\n");
    t.write("emptycommon/.git", "gitdir: ../repo/.git/worktrees/empty\n");
    t.write("repo/.git/worktrees/empty/commondir", "  \n");
    fs::create_dir_all(t.0.join("bare")).expect("bare");
    let starts: Vec<Option<String>> = vec![None, Some(String::new()), Some(t.at("repo")), Some(t.at("wt")), Some(t.at("nogitdir")), Some(t.at("nocommon")), Some(t.at("emptycommon")), Some(t.at("bare"))];
    let home_key = if cfg!(windows) { "USERPROFILE" } else { "HOME" };
    let base = |extra: &[(&'static str, String)]| {
        let mut m: BTreeMap<&str, String> = BTreeMap::new();
        m.insert(home_key, t.at("home"));
        for (k, v) in extra {
            m.insert(k, v.clone());
        }
        m
    };
    let scenarios: Vec<(&str, BTreeMap<&str, String>, Vec<String>)> = vec![
        ("bare", base(&[]), vec![]),
        ("full", base(&[("CTXROUTE_CONFIG_PATH", t.at("cfg/full.json"))]), vec![]),
        ("relative", base(&[("CTXROUTE_CONFIG_PATH", t.at("cfg/relative.json"))]), vec![]),
        ("broken", base(&[("CTXROUTE_CONFIG_PATH", t.at("cfg/broken.json"))]), vec![]),
        ("array", base(&[("CTXROUTE_CONFIG_PATH", t.at("cfg/array.json"))]), vec![]),
        ("bom", base(&[("CTXROUTE_CONFIG_PATH", t.at("cfg/bom.json"))]), vec![]),
        ("httparray", base(&[("CTXROUTE_CONFIG_PATH", t.at("cfg/http-array.json"))]), vec![]),
        ("missing", base(&[("CTXROUTE_CONFIG_PATH", t.at("cfg/none.json"))]), vec![]),
        ("argv", base(&[]), vec!["node".into(), "x.js".into(), "--ctxroute-config".into(), t.at("cfg/full.json")]),
        ("argvrel", base(&[]), vec!["--ctxroute-config".into(), "rel.json".into()]),
        ("appdata", base(&[("APPDATA", t.at("appdata")), ("XDG_CONFIG_HOME", t.at("appdata"))]), vec![]),
        // macOS derives its conventional path from the home alone: two other homes give it the
        // three answers the floor asks for (a runner saw 1, 2026-11-27).
        ("otherhome", base(&[(home_key, t.at("home2"))]), vec![]),
        ("relhome", base(&[(home_key, "relhome".into())]), vec![]),
        ("appdatarel", base(&[("APPDATA", "rel".into()), ("XDG_CONFIG_HOME", "rel".into())]), vec![]),
        ("envdirs", base(&[("CTXROUTE_STATE_DIR", "st/./x/..".into()), ("CTXROUTE_DOCS_DIR", t.at("d")), ("CTXROUTE_SESSIONDOCS_DIR", String::new()), ("CTXROUTE_CONFIG_PATH", t.at("cfg/full.json"))]), vec![]),
        ("roots", base(&[("CTXROUTE_FLEET_HOOKS_DIR", t.at("fleet")), ("CTXROUTE_FILEDOCS_DIR", String::new()), ("CTXROUTE_TRANSCRIPTS_DIR", "tr".into()), ("CTXROUTE_SKILLS_DIR", t.at("sk")), ("CTXROUTE_SECRETS_DIR", String::new())]), vec![]),
        ("port", base(&[("CTXROUTE_HTTP_PORT", "9123".into()), ("CTXROUTE_CONFIG_PATH", t.at("cfg/full.json"))]), vec![]),
        ("badport", base(&[("CTXROUTE_HTTP_PORT", "x".into())]), vec![]),
    ];
    for (_label, env, argv) in &scenarios {
        let argv: Vec<&str> = argv.iter().map(String::as_str).collect();
        compare(&mut j, env, &argv, &root, &cwd, &starts);
    }
    for (name, min) in [("configPath", 5), ("stateDir", 5), ("docsDir", 4), ("httpEndpoint", 4), ("httpWorkers", 2), ("fleetHooksDir", 2), ("gitCommonDir", 5), ("conventionalConfigPath", 3)] {
        j.floor(name, min);
    }
    j.check("paths.runtime", "labels", vec![s("fleetHooksLabel"), object(vec![]), JsValue::Array(vec![])], Ok(s(&rt::fleet_hooks_label())));
    j.check("paths.runtime", "labels", vec![s("secretsLabel"), object(vec![]), JsValue::Array(vec![])], Ok(s(&rt::secrets_label())));
    let roots = JsValue::Array(rt::HARNESS_ROOTS.iter().map(|(n, seg)| object(vec![("name", s(n)), ("segments", JsValue::Array(seg.iter().map(|x| s(x)).collect()))])).collect());
    j.check("paths.runtime", "roots", vec![s("harnessRoots"), object(vec![]), JsValue::Array(vec![])], Ok(roots));
}

#[test]
fn gitdir_line_equals_node() {
    let mut j = Judge::spawn();
    let texts = [
        "gitdir: a", "  gitdir:   b  ", "x\ngitdir: c\n", "gitdir:\n  d", "gitdir:", "gitdir: ", "gitdir:   \n", "\r\n gitdir:e f \r\n", "nope", "",
        "gitdir: g\ngitdir: h", "xgitdir: i", "gitdir:\u{a0}j\u{3000}", "a\u{2028}gitdir: k", "gitdir: \t", "GITDIR: l", "gitdir: m\n\n\n",
    ];
    for t in texts {
        let mine = rt::gitdir_pointer(&JsStr::from(t)).map_or(JsValue::Null, JsValue::String);
        j.check("regex.gitdir", "gitdir", vec![s(t)], Ok(mine));
    }
    j.floor("gitdir", 9);
}
