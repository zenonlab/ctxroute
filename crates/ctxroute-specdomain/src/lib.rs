//! The EXHAUSTIVE domains of the Node repository's `test/spec-differential.test.js`, copied
//! generator for generator (same values, same order) so a Rust verdict lines up with Node's
//! case by case, and the real doc corpus. Test support only: no engine crate depends on it.
//! WARNING: the copy is pinned by the SHA-256 of that file (`SPEC_TEST_SHA256`). When the Node
//! generators change, every differential using this crate turns RED until the copy is re-ported
//! and the hash re-recorded: drift is never silent.
#![forbid(unsafe_code)]

pub mod corpus;
pub mod file;
pub mod sources;

use ctxroute_jsvalue::JsValue;

pub const SPEC_TEST: &str = "test/spec-differential.test.js";
pub const SPEC_TEST_SHA256: &str = "191096d10c84297ba3e20611bcea562dbec77f882ad389de4b433a06ebbda39f";

/// The three atoms every domain is written on.
pub const A: [&str; 3] = ["aaa", "bbb", "ccc"];

pub fn s(text: &str) -> JsValue {
    JsValue::from(text)
}

pub fn list(items: &[&str]) -> JsValue {
    JsValue::Array(items.iter().map(|x| s(x)).collect())
}

/// `sousEnsembles`: every subset, in the bit-counting order of the Node generator.
pub fn subsets<T: Clone>(xs: &[T]) -> Vec<Vec<T>> {
    (0..1usize << xs.len()).map(|k| xs.iter().enumerate().filter(|(i, _)| k & (1 << i) != 0).map(|(_, x)| x.clone()).collect()).collect()
}
