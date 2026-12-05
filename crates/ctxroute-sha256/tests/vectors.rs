//! FIPS 180-4 / NIST CAVP official vectors, plus the streaming path equal to the one-shot path at
//! every block boundary. The differential against Node's `crypto` is `tests/node_differential.rs`.

use ctxroute_sha256::{Sha256, digest, hex};

#[test]
fn sha256_matches_the_official_fips_180_4_vectors() {
    assert_eq!(hex(b""), "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
    assert_eq!(hex(b"abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
    assert_eq!(
        hex(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"),
        "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
    );
    let million_a = vec![b'a'; 1_000_000];
    assert_eq!(hex(&million_a), "cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0");
}

#[test]
fn sha256_streaming_equals_one_shot_across_block_boundaries() {
    let data: Vec<u8> = (0..300u32).map(|i| (i * 7 + 3) as u8).collect();
    for len in [0, 1, 55, 56, 63, 64, 65, 119, 120, 128, 300] {
        for split in [0, 1.min(len), len / 2, len] {
            let mut h = Sha256::new();
            h.update(&data[..split]);
            h.update(&data[split..len]);
            assert_eq!(h.finish(), digest(&data[..len]), "len {len} split {split}");
        }
    }
}
