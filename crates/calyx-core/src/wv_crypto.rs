//! Pure-Rust Widevine L3 cryptographic primitives (RSA-2048 PSS/OAEP, SHA-1, AES-128-CMAC).

use crate::be_bytes::array;
use crate::error::{CalyxError, CalyxResult};
use crate::rsa_bignum::rsa2048_modpow;
use aes::Aes128;
use aes::cipher::{BlockDecryptMut, BlockEncrypt, KeyInit, KeyIvInit, generic_array::GenericArray};

type Aes128CbcDec = cbc::Decryptor<Aes128>;

pub fn parse_rsa2048_der(der: &[u8]) -> CalyxResult<([u8; 256], [u8; 256])> {
    let seq_len = match der {
        [0x30, seq_len, ..] if der.len() >= 520 => *seq_len,
        _ => return Err(CalyxError::Drm("Invalid RSA DER header".to_string())),
    };
    let pos = if seq_len & 0x80 != 0 {
        2 + (seq_len & 0x7f) as usize
    } else {
        2
    };
    let (_ver, p1) = read_asn1_int(der, pos)?;
    let (n_slice, p2) = read_asn1_int(der, p1)?;
    let (_e, p3) = read_asn1_int(der, p2)?;
    let (d_slice, _) = read_asn1_int(der, p3)?;
    Ok((to_fixed_256(n_slice), to_fixed_256(d_slice)))
}

fn read_asn1_int(buf: &[u8], pos: usize) -> CalyxResult<(&[u8], usize)> {
    let Some([0x02, len_byte]) = array::<2>(buf, pos) else {
        return Err(CalyxError::Drm("ASN.1 INTEGER expected".to_string()));
    };
    let mut pos = pos + 2;
    let mut len = len_byte as usize;
    if len & 0x80 != 0 {
        let nbytes = len & 0x7f;
        let len_bytes = buf
            .get(pos..pos + nbytes)
            .filter(|_| nbytes <= 4)
            .ok_or_else(|| CalyxError::Drm("Invalid ASN.1 length".to_string()))?;
        len = len_bytes.iter().fold(0, |acc, &b| (acc << 8) | b as usize);
        pos += nbytes;
    }
    let int = buf
        .get(pos..pos + len)
        .ok_or_else(|| CalyxError::Drm("ASN.1 INTEGER truncated".to_string()))?;
    // Leading zero bytes go; an all-zero integer keeps its last byte.
    let first = int
        .iter()
        .position(|&b| b != 0)
        .unwrap_or(int.len().saturating_sub(1));
    Ok((int.get(first..).unwrap_or(int), pos + len))
}

fn to_fixed_256(src: &[u8]) -> [u8; 256] {
    let mut out = [0u8; 256];
    let tail = src.get(src.len().saturating_sub(256)..).unwrap_or(src);
    if let Some(dst) = out.get_mut(256 - tail.len()..) {
        dst.copy_from_slice(tail);
    }
    out
}

#[expect(
    clippy::indexing_slicing,
    reason = "fixed SHA-1 schedule: indices stay within the 64-byte block and the 80 words"
)]
pub fn sha1(data: &[u8]) -> [u8; 20] {
    let mut h: [u32; 5] = [0x67452301, 0xEFCDAB89, 0x98BADCFE, 0x10325476, 0xC3D2E1F0];
    let bit_len = (data.len() as u64) * 8;
    let mut padded = data.to_vec();
    padded.push(0x80);
    while (padded.len() % 64) != 56 {
        padded.push(0);
    }
    padded.extend_from_slice(&bit_len.to_be_bytes());
    // Always whole blocks: the padding above makes the length a multiple of 64.
    for chunk in padded.as_chunks::<64>().0 {
        let mut w = [0u32; 80];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                chunk[i * 4],
                chunk[i * 4 + 1],
                chunk[i * 4 + 2],
                chunk[i * 4 + 3],
            ]);
        }
        for i in 16..80 {
            w[i] = (w[i - 3] ^ w[i - 8] ^ w[i - 14] ^ w[i - 16]).rotate_left(1);
        }
        let (mut a, mut b, mut c, mut d, mut e) = (h[0], h[1], h[2], h[3], h[4]);
        for (i, &wi) in w.iter().enumerate() {
            let (f, k) = match i {
                0..=19 => ((b & c) | ((!b) & d), 0x5A827999),
                20..=39 => (b ^ c ^ d, 0x6ED9EBA1),
                40..=59 => ((b & c) | (b & d) | (c & d), 0x8F1BBCDC),
                _ => (b ^ c ^ d, 0xCA62C1D6),
            };
            let temp = a
                .rotate_left(5)
                .wrapping_add(f)
                .wrapping_add(e)
                .wrapping_add(k)
                .wrapping_add(wi);
            e = d;
            d = c;
            c = b.rotate_left(30);
            b = a;
            a = temp;
        }
        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
    }
    let mut out = [0u8; 20];
    for (i, &v) in h.iter().enumerate() {
        out[i * 4..i * 4 + 4].copy_from_slice(&v.to_be_bytes());
    }
    out
}

fn mgf1_sha1(seed: &[u8], len: usize) -> Vec<u8> {
    let mut out = Vec::with_capacity(len + 20);
    let mut counter = 0u32;
    while out.len() < len {
        let mut buf = Vec::with_capacity(seed.len() + 4);
        buf.extend_from_slice(seed);
        buf.extend_from_slice(&counter.to_be_bytes());
        out.extend_from_slice(&sha1(&buf));
        counter += 1;
    }
    out.truncate(len);
    out
}

pub fn rsa_pss_sha1_sign(msg: &[u8], d: &[u8; 256], n: &[u8; 256]) -> [u8; 256] {
    let m_hash = sha1(msg);
    let salt = sha1(&[&m_hash[..], b"calyx-wv-salt"].concat());
    let mut m_prime = vec![0u8; 8];
    m_prime.extend_from_slice(&m_hash);
    m_prime.extend_from_slice(&salt);
    let h = sha1(&m_prime);
    let mut db = vec![0u8; 256 - 20 - 20 - 2];
    db.push(0x01);
    db.extend_from_slice(&salt);
    let db_mask = mgf1_sha1(&h, db.len());
    for (x, m) in db.iter_mut().zip(db_mask.iter()) {
        *x ^= *m;
    }
    if let Some(top) = db.first_mut() {
        *top &= 0x7f;
    }
    let mut em = [0u8; 256];
    em[..235].copy_from_slice(&db);
    em[235..255].copy_from_slice(&h);
    em[255] = 0xbc;
    rsa2048_modpow(&em, d, n)
}

pub fn rsa_oaep_sha1_decrypt(ct: &[u8; 256], d: &[u8; 256], n: &[u8; 256]) -> CalyxResult<Vec<u8>> {
    let em = rsa2048_modpow(ct, d, n);
    let mut seed = [0u8; 20];
    seed.copy_from_slice(&em[1..21]);
    let mut db = em[21..256].to_vec();
    let seed_mask = mgf1_sha1(&db, 20);
    for (s, m) in seed.iter_mut().zip(seed_mask.iter()) {
        *s ^= *m;
    }
    let db_mask = mgf1_sha1(&seed, db.len());
    for (x, m) in db.iter_mut().zip(db_mask.iter()) {
        *x ^= *m;
    }
    // After the 20-byte label hash: zero padding, 0x01, then the message.
    let no_sep = || CalyxError::Drm("RSA-OAEP padding separator 0x01 not found".to_string());
    let padded = db.get(20..).ok_or_else(no_sep)?;
    let sep = padded.iter().position(|&b| b == 0x01).ok_or_else(no_sep)?;
    Ok(padded.get(sep + 1..).unwrap_or_default().to_vec())
}

#[expect(
    clippy::indexing_slicing,
    reason = "block offsets come from data.len(): no slice ends past it"
)]
pub fn aes128_cmac(key: &[u8; 16], data: &[u8]) -> [u8; 16] {
    let cipher = Aes128::new(key.into());
    let mut l = [0u8; 16];
    cipher.encrypt_block(GenericArray::from_mut_slice(&mut l));
    let k1 = dbl_block(l);
    let k2 = dbl_block(k1);
    let n_blocks = if data.is_empty() {
        1
    } else {
        data.len().div_ceil(16)
    };
    let complete = !data.is_empty() && data.len().is_multiple_of(16);
    let mut x = [0u8; 16];
    for i in 0..n_blocks {
        let mut m_block = [0u8; 16];
        let start = i * 16;
        if i + 1 < n_blocks {
            m_block.copy_from_slice(&data[start..start + 16]);
        } else if complete {
            m_block.copy_from_slice(&data[start..start + 16]);
            for j in 0..16 {
                m_block[j] ^= k1[j];
            }
        } else {
            let rem = data.len().saturating_sub(start);
            if rem > 0 {
                m_block[..rem].copy_from_slice(&data[start..]);
            }
            m_block[rem] = 0x80;
            for j in 0..16 {
                m_block[j] ^= k2[j];
            }
        }
        for j in 0..16 {
            x[j] ^= m_block[j];
        }
        cipher.encrypt_block(GenericArray::from_mut_slice(&mut x));
    }
    x
}

/// The block shifted left one bit, as a 128-bit number, reduced by 0x87.
fn dbl_block(b: [u8; 16]) -> [u8; 16] {
    let mut out = (u128::from_be_bytes(b) << 1).to_be_bytes();
    if (b[0] & 0x80) != 0 {
        out[15] ^= 0x87;
    }
    out
}

pub fn decrypt_aes128_cbc_key(
    enc_key: &[u8; 16],
    iv: &[u8; 16],
    ct: &[u8],
) -> CalyxResult<[u8; 16]> {
    let Some(mut buf) = array::<16>(ct, 0) else {
        return Err(CalyxError::Drm(
            "Encrypted content_key < 16 bytes".to_string(),
        ));
    };
    let mut dec = Aes128CbcDec::new(enc_key.into(), iv.into());
    dec.decrypt_block_mut(GenericArray::from_mut_slice(&mut buf));
    Ok(buf)
}

#[cfg(test)]
#[path = "../tests/unit/wv_crypto.rs"]
mod tests;
