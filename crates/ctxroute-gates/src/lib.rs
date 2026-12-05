//! Mechanical gates of the ctxroute Rust workspace (`cargo gates`). Std only, like every crate.
//! Each gate is a pure function of the loaded workspace, reports what it examined (zero examined
//! is red) and is proven red by the tests in `tests/`.
#![forbid(unsafe_code)]

pub mod address;
pub mod budget;
pub mod compile;
pub mod confine;
pub mod deps;
pub mod english;
pub mod filemap;
pub mod language_doc;
pub mod ledger;
pub mod lexer;
pub mod listing;
pub mod numeric;
pub mod owners;
pub mod report;
pub mod size;
pub mod text;
pub mod twin;
pub mod workspace;

use report::Report;
use workspace::Workspace;

/// Runs every gate over one loaded workspace.
pub fn run_all(ws: &Workspace, node: Option<&[String]>) -> Vec<Report> {
    let rust_files: Vec<_> = ws.crates.iter().flat_map(|c| &c.files).cloned().collect();
    vec![
        size::check(&ws.crates),
        deps::check_lock(ws.lock.as_deref(), &ws.crates),
        deps::check_proc_macro(&ws.crates),
        deps::check_doctest(&ws.crates),
        text::check_ascii(&ws.texts),
        text::check_personal(&ws.texts),
        confine::check_unsafe(&ws.crates),
        budget::check(&ws.crates, ws.budgets.as_deref()),
        ledger::check(ws.ledger.as_deref(), &rust_files, &ws.tracked, node),
        confine::check_exit(&ws.crates),
        filemap::check(&ws.tracked, ws.file_map.as_deref()),
        address::check(&ws.crates, &address::owners()),
        numeric::check(&ws.crates),
        listing::check(&ws.crates),
        owners::check(&ws.crates),
        twin::check(&ws.crates),
    ]
}

const USAGE: &str = "usage: ci [--root <workspace>] | compile-budget [--root <workspace>] [--target-dir <dir>]";

/// The command line. Ok(true) = every gate green.
pub fn cli(args: &[String]) -> Result<bool, String> {
    let mut root = std::path::PathBuf::from(".");
    let mut target_dir = None;
    let mut rest = args.iter();
    let command = rest.next().map(String::as_str);
    if !matches!(command, Some("ci" | "compile-budget")) {
        return Err(format!("REFUSED: unknown command {command:?}; {USAGE}"));
    }
    while let Some(arg) = rest.next() {
        match (arg.as_str(), rest.next()) {
            ("--root", Some(dir)) => root = dir.into(),
            ("--target-dir", Some(dir)) if command == Some("compile-budget") => target_dir = Some(dir.into()),
            _ => return Err(format!("REFUSED: unknown argument {arg:?}; {USAGE}")),
        }
    }
    let reports = if command == Some("compile-budget") {
        workspace::load(&root)?;
        let dir = target_dir.unwrap_or_else(|| compile::default_target_dir(&root));
        compile::measure(&root, &dir, &compile::default_dev_dir(&root))?
    } else {
        let ws = workspace::load(&root)?;
        let node = ledger::node_files()?;
        let mut reports = run_all(&ws, node.as_deref());
        reports.push(english::check(&root)?);
        match language_doc::language_doc()? {
            Some((_, text)) => reports.push(language_doc::check(&text, &ctxroute_frontmatter::known_keys())),
            None => println!("G24 language doc: not provided ({}), unknown", language_doc::LANGUAGE_DOC_ENV),
        }
        reports
    };
    for r in &reports {
        println!("{}", r.render());
    }
    Ok(reports.iter().all(Report::passed))
}
