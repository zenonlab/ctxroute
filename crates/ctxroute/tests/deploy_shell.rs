//! `deploy` as a PROCESS against Node's `tools/deploy.js`, on throwaway git repositories (the
//! `test/deploy.test.js` recipe: a real `git init`, a controllable `test` script `node -e
//! process.exit(N)`): every refusal (no `--deployed`, relative, absent directory, not a git
//! repository, dirty tree, red suite, no `test` script), a drift reconciled file for file then
//! re-judged by `doctor --deployed`, and a copy already in step.
//! Equal: stdout, stderr and the exit code, byte for byte, once each side's OWN deployed copy is
//! named `<DEPLOYED>` (a deploy writes into it, so the two sides never share one). The deployed
//! copies are also compared file for file after the run.

use std::path::{Path, PathBuf};
use std::process::Command;

mod common;
use common::{Tree, put};

fn git(dir: &Path, args: &[&str]) {
    let mut c = Command::new("git");
    for (k, _) in std::env::vars().filter(|(k, _)| k.starts_with("GIT_")) {
        c.env_remove(k);
    }
    let ok = c.args(["-c", "user.name=t", "-c", "user.email=t@t", "-c", "core.autocrlf=false"]).args(args).current_dir(dir).output().unwrap().status.success();
    assert!(ok, "assert: git {args:?}");
}

/// A committed repository whose `test` script exits with `code` (or has no script at all).
fn fake_repo(dir: &Path, code: Option<u8>) {
    put(&dir.join("src").join("a.js"), "a\r\nb\n");
    put(&dir.join("src").join("deep").join("b.js"), "b\n");
    let pkg = code.map_or(r#"{"name":"fake"}"#.to_string(), |c| format!(r#"{{"name":"fake","scripts":{{"test":"node -e process.exit({c})"}}}}"#));
    put(&dir.join("package.json"), &pkg);
    git(dir, &["init", "-q"]);
    git(dir, &["add", "-A"]);
    git(dir, &["commit", "-q", "-m", "fake"]);
}

/// A deployed copy: `drift` leaves `b.js` stale and `a.js` absent.
fn deployed(dir: &Path, drift: bool) {
    put(&dir.join("src").join("deep").join("b.js"), if drift { "old\n" } else { "b\n" });
    if !drift {
        put(&dir.join("src").join("a.js"), "a\nb\n");
    }
    std::fs::create_dir_all(dir).unwrap();
}

type Outcome = (i32, String, String);

fn run(mut cmd: Command, base: &Path, repo: &Path, dir: &Path) -> Outcome {
    for (k, _) in std::env::vars().filter(|(k, _)| k.starts_with("CTXROUTE_")) {
        cmd.env_remove(k);
    }
    cmd.current_dir(base)
        .env("CTXROUTE_REPO_DIR", repo)
        .env("CTXROUTE_STATE_DIR", base.join("state"))
        .env("CTXROUTE_CONFIG_PATH", base.join("config.json"))
        .env("CTXROUTE_FLEET_HOOKS_DIR", base.join("claude").join("hooks"));
    let out = cmd.output().expect("spawn");
    let side = dir.to_string_lossy().into_owned();
    let clean = |b: &[u8]| String::from_utf8_lossy(b).replace(&side, "<DEPLOYED>");
    (out.status.code().unwrap_or(-1), clean(&out.stdout), clean(&out.stderr))
}

/// One case: the repository, the deployed copy's state (`None`: absent), the arguments
/// (`DIR` stands for the side's own deployed copy).
struct Case<'a>(&'a Path, Option<bool>, Vec<&'a str>);

fn batch(base: &Path, cases: Vec<Case>) -> Vec<Outcome> {
    let node_repo = PathBuf::from(std::env::var(ctxroute_oracle::NODE_REPO_ENV).expect("REFUSED: CTXROUTE_NODE_ORACLE is not set"));
    std::thread::scope(|s| {
        let runs: Vec<_> = cases
            .iter()
            .enumerate()
            .map(|(i, Case(repo, state, args))| {
                let side = |name: &str| {
                    let dir = base.join(format!("deployed-{i}-{name}"));
                    if let Some(drift) = state {
                        deployed(&dir, *drift);
                    }
                    let args: Vec<String> = args.iter().map(|a| if *a == "DIR" { dir.to_string_lossy().into_owned() } else { a.to_string() }).collect();
                    (dir, args)
                };
                let ((nd, na), (rd, ra)) = (side("node"), side("rust"));
                let script = node_repo.join("tools").join("deploy.js");
                let node = s.spawn(move || {
                    let mut c = Command::new("node");
                    c.arg(script).args(&na);
                    (run(c, base, repo, &nd), nd)
                });
                let rust = s.spawn(move || {
                    let mut c = Command::new(env!("CARGO_BIN_EXE_ctxroute"));
                    c.arg("deploy").args(&ra);
                    (run(c, base, repo, &rd), rd)
                });
                (args, node, rust)
            })
            .collect();
        runs.into_iter()
            .map(|(args, node, rust)| {
                let ((n, nd), (r, rd)) = (node.join().unwrap(), rust.join().unwrap());
                assert_eq!(r, n, "assert: deploy {args:?}");
                for f in ["src/a.js", "src/deep/b.js"] {
                    assert_eq!(std::fs::read(rd.join(f)).ok(), std::fs::read(nd.join(f)).ok(), "assert: deployed {f} after deploy {args:?}");
                }
                n
            })
            .collect()
    })
}

fn base(tag: &str) -> (PathBuf, Tree) {
    let base = std::env::temp_dir().join(format!("ctxroute-deploy-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    put(&base.join("config.json"), "{}");
    (base.clone(), Tree(base))
}

#[test]
fn deploy_reconciles_like_node() {
    let (base, _t) = base("copy");
    let clean = base.join("clean");
    fake_repo(&clean, Some(0));
    let o = batch(&base, vec![Case(&clean, Some(true), vec!["--deployed", "DIR"]), Case(&clean, Some(false), vec!["--deployed", "DIR"])]);
    assert!(o[0].0 == 0 && o[0].1.contains("copied src/a.js") && o[0].1.contains("judge confirms"), "assert: anti-vacuity, a drift reconciled and re-judged:\n{}{}", o[0].1, o[0].2);
    assert!(o[1].1.contains("nothing to copy"), "assert: a copy in step copies nothing");
}

#[test]
fn deploy_refuses_like_node() {
    let (base, _t) = base("refuse");
    let (clean, red, dirty, none, plain) = (base.join("clean"), base.join("red"), base.join("dirty"), base.join("none"), base.join("absent"));
    fake_repo(&clean, Some(0));
    fake_repo(&red, Some(1));
    fake_repo(&dirty, Some(0));
    put(&dirty.join("src").join("new.js"), "untracked\n");
    fake_repo(&none, None);
    let o = batch(&base, vec![
        Case(&clean, Some(false), vec![]),
        Case(&clean, Some(false), vec!["--deployed", "relative/x"]),
        Case(&clean, None, vec!["--deployed", "DIR"]),
        Case(&dirty, Some(true), vec!["--deployed", "DIR"]),
        Case(&red, Some(true), vec!["--deployed", "DIR"]),
        Case(&none, Some(true), vec!["--deployed", "DIR"]),
        Case(&plain, Some(true), vec!["--deployed", "DIR"]),
    ]);
    let refused: Vec<i32> = o.iter().map(|x| x.0).collect();
    assert_eq!(refused, vec![1; 7], "assert: every refusal exits 1");
    let reasons = ["REQUIRED", "relative", "does not exist", "dirty-tree", "red-suite", "no \"test\" script", "git status failed"];
    for (out, why) in o.iter().zip(reasons) {
        assert!(out.2.contains(why), "assert: the refusal names {why:?}:\n{}", out.2);
    }
}
