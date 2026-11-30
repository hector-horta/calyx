use super::*;

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

#[test]
fn sha1_matches_fips_180_vectors() {
    assert_eq!(hex(&sha1(b"")), "da39a3ee5e6b4b0d3255bfef95601890afd80709");
    assert_eq!(
        hex(&sha1(b"abc")),
        "a9993e364706816aba3e25717850c26c9cd0d89d"
    );
    // 56 bytes: the padding spills into a second 64-byte block.
    assert_eq!(
        hex(&sha1(
            b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"
        )),
        "84983e441c3bd26ebaae4aa1f95129e5e54670f1"
    );
}

fn unhex(s: &str) -> Vec<u8> {
    s.as_bytes()
        .chunks(2)
        .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap())
        .collect()
}

fn block(s: &str) -> [u8; 16] {
    unhex(s).try_into().unwrap()
}

/// RFC 4493 section 4: the subkeys K1 and K2 come from doubling L.
#[test]
fn cmac_subkeys_match_rfc_4493() {
    let l = block("7df76b0c1ab899b33e42f047b91b546f");
    let k1 = dbl_block(l);
    assert_eq!(hex(&k1), "fbeed618357133667c85e08f7236a8de");
    assert_eq!(hex(&dbl_block(k1)), "f7ddac306ae266ccf90bc11ee46d513b");
}

/// RFC 4493 section 4: AES-CMAC of 0, 16, 40 and 64 bytes.
#[test]
fn cmac_matches_rfc_4493_vectors() {
    let key = block("2b7e151628aed2a6abf7158809cf4f3c");
    let msg = unhex(concat!(
        "6bc1bee22e409f96e93d7e117393172a",
        "ae2d8a571e03ac9c9eb76fac45af8e51",
        "30c81c46a35ce411e5fbc1191a0a52ef",
        "f69f2445df4f9b17ad2b417be66c3710",
    ));
    let cases = [
        (0, "bb1d6929e95937287fa37d129b756746"),
        (16, "070a16b46b4d4144f79bdd9dd04a287c"),
        (40, "dfa66747de9ae63030ca32611497c827"),
        (64, "51f0bebf7e3b9d92fc49741779363cfe"),
    ];
    for (len, mac) in cases {
        assert_eq!(hex(&aes128_cmac(&key, &msg[..len])), mac, "{len} bytes");
    }
}
