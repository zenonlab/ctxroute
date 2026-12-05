//! Embeds `ctxroute.exe.manifest` into the Windows binary (MSVC linker, no library): it selects
//! Windows' segment heap, which hands freed memory back to the system where the default heap
//! keeps it committed. Measured 2026-11-27 on the fleet corpus: every doc edit made the daemon
//! re-derive the corpus, and the default heap kept the derivation's peak committed for good.
//! WARNING: only the MSVC target links with `link.exe`; every other target (Linux, macOS, GNU
//! Windows) gets nothing from here, and the binary's behaviour is the same everywhere.
//! WARNING: never drop the manifest to "simplify": the memory test of the delivered daemon is
//! what proves it, see FILE-MAP.md.

fn main() {
    let manifest = "ctxroute.exe.manifest";
    println!("cargo:rerun-if-changed={manifest}");
    println!("cargo:rerun-if-changed=build.rs");
    let os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    let env = std::env::var("CARGO_CFG_TARGET_ENV").unwrap_or_default();
    if os == "windows" && env == "msvc" {
        let dir = std::env::var("CARGO_MANIFEST_DIR").expect("cargo sets CARGO_MANIFEST_DIR");
        let path = std::path::Path::new(&dir).join(manifest);
        println!("cargo:rustc-link-arg-bins=/MANIFEST:EMBED");
        println!("cargo:rustc-link-arg-bins=/MANIFESTINPUT:{}", path.display());
    }
}
