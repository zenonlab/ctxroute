//! Every gate seen RED on a sabotaged input and green on a clean one (a gate never seen failing
//! is a gate assumed to work).

use ctxroute_gates::workspace::{CrateSrc, SrcFile, manifest_name};
use ctxroute_gates::{confine, deps, filemap, lexer, numeric, size};

fn krate(name: &str, files: &[(&str, &str)]) -> CrateSrc {
    CrateSrc {
        name: name.to_string(),
        manifest: format!("[package]\nname = \"{name}\"\n"),
        files: files.iter().map(|(rel, text)| SrcFile { rel: rel.to_string(), text: text.to_string() }).collect(),
    }
}

fn lines(n: usize) -> String {
    (0..n).map(|i| format!("let x{i} = {i};\n")).collect()
}

#[test]
fn lexer_blanks_comments_and_literals_only() {
    let src = "let a = \"unsafe\"; // unsafe\n/* unsafe /* nested */ */ let b = r#\"extern\"#;\nlet c = '\"'; fn f<'a>() {}\n";
    let s = lexer::scan(src);
    assert!(lexer::word_lines(&s.code, "unsafe").is_empty());
    assert!(lexer::word_lines(&s.code, "extern").is_empty());
    assert!(s.code.contains("let b") && s.code.contains("fn f<'a>()"));
    assert_eq!((s.code_lines, s.total_lines), (3, 3));
    assert_eq!(lexer::word_lines("unsafe_code\nx unsafe {", "unsafe"), vec![2]);
}

#[test]
fn g1_size_red_on_big_file_big_crate_and_crumbs() {
    let ok = krate("a", &[("crates/a/src/lib.rs", &lines(40))]);
    assert!(size::check(&[ok]).passed());
    let big_file = krate("b", &[("crates/b/src/lib.rs", &lines(301))]);
    assert!(!size::check(&[big_file]).passed());
    let many: Vec<String> = (0..8).map(|_| lines(260)).collect();
    let files: Vec<(String, &str)> = many.iter().enumerate().map(|(i, t)| (format!("f{i}.rs"), t.as_str())).collect();
    let refs: Vec<(&str, &str)> = files.iter().map(|(p, t)| (p.as_str(), *t)).collect();
    assert!(!size::check(&[krate("c", &refs)]).passed());
    assert!(!size::check(&[krate("d", &[("crates/d/src/lib.rs", &lines(5))])]).passed());
    assert!(!size::check(&[]).passed(), "examined nothing must be red");
}

#[test]
fn g1_counts_each_integration_test_as_its_own_crate() {
    let src: Vec<String> = (0..7).map(|_| lines(260)).collect();
    let mut files: Vec<(String, String)> = src.iter().enumerate().map(|(i, t)| (format!("crates/e/src/f{i}.rs"), t.clone())).collect();
    files.push(("crates/e/tests/a.rs".into(), lines(250)));
    files.push(("crates/e/tests/b.rs".into(), lines(250)));
    let refs = |f: &[(String, String)]| -> Vec<(String, String)> { f.to_vec() };
    let as_krate = |f: &[(String, String)]| {
        let r: Vec<(&str, &str)> = f.iter().map(|(p, t)| (p.as_str(), t.as_str())).collect();
        krate("e", &r)
    };
    assert!(size::check(&[as_krate(&files)]).passed(), "1820 package lines + two 250-line test crates is green");
    let mut module = refs(&files);
    module.push(("crates/e/tests/common/mod.rs".into(), lines(250)));
    assert!(!size::check(&[as_krate(&module)]).passed(), "a module under tests/ is part of the package count");
    let mut in_src = refs(&files);
    in_src.push(("crates/e/src/g.rs".into(), lines(250)));
    assert!(!size::check(&[as_krate(&in_src)]).passed(), "the same lines in src/ break the crate ceiling");
    let mut big = refs(&files);
    big.push(("crates/e/tests/c.rs".into(), lines(301)));
    assert!(!size::check(&[as_krate(&big)]).passed(), "a test crate keeps the file ceiling");
    let entry = krate("bin", &[("crates/bin/src/main.rs", &lines(20)), ("crates/bin/tests/t.rs", &lines(200))]);
    assert!(size::check(&[entry]).passed(), "a binary-only package is an entry, never crumbs");
    let crumbs = krate("lib", &[("crates/lib/src/lib.rs", &lines(20)), ("crates/lib/tests/t.rs", &lines(200))]);
    assert!(!size::check(&[crumbs]).passed(), "a 20-line library stays crumbs, whatever its tests");
}

#[test]
fn g2_lock_red_on_external_or_unknown_package() {
    let ws = [krate("a", &[])];
    assert!(deps::check_lock(Some("version = 4\n[[package]]\nname = \"a\"\nversion = \"0.0.0\"\n"), &ws).passed());
    let external = "[[package]]\nname = \"a\"\n[[package]]\nname = \"serde\"\nsource = \"registry+https://x\"\n";
    assert!(!deps::check_lock(Some(external), &ws).passed());
    assert!(!deps::check_lock(Some("[[package]]\nname = \"ghost\"\n"), &ws).passed());
    assert!(!deps::check_lock(None, &ws).passed());
}

#[test]
fn g3_red_on_proc_macro_manifest() {
    assert!(deps::check_proc_macro(&[krate("a", &[])]).passed());
    let mut m = krate("m", &[]);
    m.manifest.push_str("[lib]\nproc-macro = true\n");
    assert!(!deps::check_proc_macro(&[m]).passed());
}

#[test]
fn g7_red_on_unsafe_outside_sys_or_missing_forbid() {
    let root = "#![forbid(unsafe_code)]\nfn f() {}\n";
    assert!(confine::check_unsafe(&[krate("a", &[("crates/a/src/lib.rs", root)])]).passed());
    let block = "#![forbid(unsafe_code)]\nfn f() { unsafe {} }\n";
    assert!(!confine::check_unsafe(&[krate("a", &[("crates/a/src/lib.rs", block)])]).passed());
    let ffi = "extern \"C\" { fn g(); }\n";
    assert!(!confine::check_unsafe(&[krate("a", &[("crates/a/src/x.rs", ffi)])]).passed());
    assert!(!confine::check_unsafe(&[krate("a", &[("crates/a/src/main.rs", "fn main() {}\n")])]).passed());
    let sys = krate(confine::SYSTEM_CRATE, &[("crates/s/src/lib.rs", ffi)]);
    let other = krate("a", &[("crates/a/src/lib.rs", root)]);
    assert!(confine::check_unsafe(&[sys, other]).passed());
}

#[test]
fn g11_red_on_exit_outside_the_shell_crate() {
    let exits = "fn f() { std::process::exit(1) }\n";
    let imports = "use std::process::{exit, Command};\n";
    assert!(!confine::check_exit(&[krate("a", &[("x.rs", exits)])]).passed());
    assert!(!confine::check_exit(&[krate("a", &[("x.rs", imports)])]).passed());
    let clean = krate("a", &[("x.rs", "fn f() -> std::process::ExitCode { todo!() }\n")]);
    assert!(confine::check_exit(&[clean, krate("ctxroute-shell", &[("y.rs", exits)])]).passed());
}

#[test]
fn g14_red_on_unmapped_or_dead_entry() {
    let tracked = vec!["a.rs".to_string(), "FILE-MAP.md".to_string()];
    let map = "# Map\n- `a.rs`: code\n- `FILE-MAP.md`: this map\n";
    assert!(filemap::check(&tracked, Some(map)).passed());
    assert!(!filemap::check(&tracked, Some("- `a.rs`: code\n")).passed());
    assert!(!filemap::check(&tracked, Some(&format!("{map}- `gone.rs`: dead\n"))).passed());
    assert!(!filemap::check(&tracked, None).passed());
}

#[test]
fn manifest_name_reads_the_package_table_only() {
    let m = "[workspace]\nname = \"no\"\n[package]\nname = \"yes\"\n";
    assert_eq!(manifest_name(m).as_deref(), Some("yes"));
}

#[test]
fn g15_untyped_folds_red_integer_turbofish_green() {
    assert_eq!(numeric::untyped_folds("let t = xs.iter().sum();"), vec!["sum"]);
    assert_eq!(numeric::untyped_folds("let t = xs.iter().sum::<f64>();"), vec!["sum"]);
    assert_eq!(numeric::untyped_folds("let n = xs.iter().product();"), vec!["product"]);
    assert!(numeric::untyped_folds("let n = xs.iter().sum::<usize>() + ys.iter().product::<u64>();").is_empty());
    assert!(numeric::untyped_folds("let t = xs.iter().fold(0.0, |a, x| a + x); let summary = 1;").is_empty());
    let red = krate("a", &[("crates/a/src/lib.rs", "fn t(x: &[f64]) -> f64 { x.iter().sum() }\n// a .sum() in a comment is fine\n")]);
    let report = numeric::check(&[red]);
    assert_eq!((report.examined, report.violations.len()), (1, 1), "{:?}", report.violations);
    assert!(numeric::check(&[krate("b", &[("crates/b/src/lib.rs", "fn t(x: &[usize]) -> usize { x.iter().sum::<usize>() }\n")])]).passed());
}