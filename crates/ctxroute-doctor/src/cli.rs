//! `ctxroute doctor [flags]` and `ctxroute deploy --deployed <dir>`: the process around `run` and
//! `deploy::run`. Output is printed as it happens (never held to the end), then the process leaves
//! through the flushed exit.

/// `ctxroute doctor`.
pub fn cli(args: &[String]) {
    let code = match ctxroute_paths::runtime::Host::system() {
        Ok(h) => crate::run(&h, args),
        Err(refusal) => {
            eprintln!("{refusal}");
            2
        }
    };
    ctxroute_shell::exit_after_flush(code);
}

/// `ctxroute deploy`.
pub fn deploy_cli(args: &[String]) {
    let code = match ctxroute_paths::runtime::Host::system() {
        Ok(h) => crate::deploy::run(&h, args),
        Err(refusal) => {
            eprintln!("{refusal}");
            2
        }
    };
    ctxroute_shell::exit_after_flush(code);
}
