use super::*;

fn be256(value: u64) -> [u8; 256] {
    let mut out = [0u8; 256];
    out[248..].copy_from_slice(&value.to_be_bytes());
    out
}

#[test]
fn limbs_round_trip() {
    let mut bytes = [0u8; 256];
    for (i, b) in bytes.iter_mut().enumerate() {
        *b = (i * 7 + 3) as u8;
    }
    assert_eq!(limbs_to_bytes(&bytes_to_limbs(&bytes)), bytes);
}

#[test]
fn modpow_small_numbers() {
    assert_eq!(
        rsa2048_modpow(&be256(2), &be256(10), &be256(1000)),
        be256(24)
    );
}
