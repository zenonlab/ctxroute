//! The one-pass automaton against the rule-by-rule `includes` it replaced: for random pattern
//! sets and texts over a tiny alphabet (so overlaps, prefixes and suffix chains are frequent,
//! lone surrogates included), the patterns found are exactly those `includes` finds.

use ctxroute_jsvalue::JsStr;

/// xorshift64: deterministic, no dependency.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}

const ALPHABET: [u16; 5] = [b'a' as u16, b'b' as u16, b'/' as u16, 0xD83D, 0xDE00];

fn word(r: &mut Rng, max: u64) -> JsStr {
    let len = 1 + r.below(max);
    JsStr::from_units((0..len).map(|_| ALPHABET[r.below(ALPHABET.len() as u64) as usize]).collect())
}

#[test]
fn patterns_found_equal_includes() {
    let mut r = Rng(0x9E37_79B9_7F4A_7C15);
    let (mut cases, mut hits) = (0, 0);
    for _ in 0..2000 {
        let mut patterns: Vec<JsStr> = (0..1 + r.below(12)).map(|_| word(&mut r, 5)).collect();
        patterns.sort();
        patterns.dedup();
        let texts: Vec<JsStr> = (0..r.below(4)).map(|_| word(&mut r, 30)).collect();
        let got = ctxroute_match::patterns_in(&patterns, &texts);
        for (p, g) in patterns.iter().zip(&got) {
            let want = texts.iter().any(|t| t.includes(p));
            assert_eq!(*g, want, "pattern {:?} in {:?}", p.units(), texts.iter().map(JsStr::units).collect::<Vec<_>>());
            cases += 1;
            hits += usize::from(want);
        }
    }
    // Anti-vacuity: both answers were exercised many times.
    assert!(hits > 1000 && cases - hits > 1000, "too few of one answer: {hits} hits over {cases}");
}
