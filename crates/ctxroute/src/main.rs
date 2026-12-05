//! `ctxroute`: the ONE shipped binary (multi-call, decision D61). The first argument names the
//! program, the rest are exactly that program's Node arguments:
//!   ctxroute hook <shell> [args]        a hook shell (Node `node src/hooks/<shell>.js`)
//!   ctxroute daemon                     the long-lived daemon (Node `src/hooks/http-daemon.js`)
//!   ctxroute corpus-tools <tool> [args] check-collisions, lint-corpus, scope-reach, language-doc
//!   ctxroute wiring <tool> [args]       wiring-generate, render-units, declare-http-address
//!   ctxroute explain [args]             explain
//!   ctxroute doctor [args]              the dead-man switch (Node `tools/doctor.js`)
//!   ctxroute deploy --deployed <dir>    reconcile a deployed copy (Node `tools/deploy.js`)
//! WARNING: ONE binary, ONE link: six binaries relinked on every change of a shared crate (G4
//! measured 3.5 s against its 3 s ceiling). An unknown program is a named refusal, exit 2.

#![forbid(unsafe_code)]

const PROGRAMS: [&str; 7] = ["hook", "daemon", "corpus-tools", "wiring", "explain", "doctor", "deploy"];

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let program = args.first().map_or("", String::as_str);
    let rest = args.get(1..).unwrap_or(&[]).to_vec();
    match program {
        "hook" => ctxroute_hooks::cli::run(rest.first().map_or("", String::as_str)),
        "daemon" => ctxroute_daemon::cli(),
        "corpus-tools" => ctxroute_corpus_tools::cli(&rest),
        "wiring" => ctxroute_wiring_cli::cli(&rest),
        "explain" => ctxroute_explain::cli(&rest),
        "doctor" => ctxroute_doctor::cli(&rest),
        "deploy" => ctxroute_doctor::cli::deploy_cli(&rest),
        other => {
            eprintln!("ctxroute: unknown program {other:?}; known: {}", PROGRAMS.join(", "));
            ctxroute_shell::exit_after_flush(2);
        }
    }
}
