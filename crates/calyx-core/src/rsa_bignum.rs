//! RSA-2048 modular exponentiation on 32 little-endian u64 limbs.

pub(crate) fn rsa2048_modpow(
    base_be: &[u8; 256],
    exp_be: &[u8; 256],
    mod_be: &[u8; 256],
) -> [u8; 256] {
    let mut result = [0u64; 32];
    result[0] = 1;
    let base = bytes_to_limbs(base_be);
    let modulus = bytes_to_limbs(mod_be);
    for &byte in exp_be.iter() {
        for bit in (0..8).rev() {
            result = mul_mod(&result, &result, &modulus);
            if (byte >> bit) & 1 == 1 {
                result = mul_mod(&result, &base, &modulus);
            }
        }
    }
    limbs_to_bytes(&result)
}

fn bytes_to_limbs(be: &[u8; 256]) -> [u64; 32] {
    let mut limbs = [0u64; 32];
    for (i, limb) in limbs.iter_mut().enumerate() {
        let idx = 256 - (i + 1) * 8;
        *limb = u64::from_be_bytes(be[idx..idx + 8].try_into().unwrap_or([0; 8]));
    }
    limbs
}

fn limbs_to_bytes(limbs: &[u64; 32]) -> [u8; 256] {
    let mut out = [0u8; 256];
    for (i, limb) in limbs.iter().enumerate() {
        let idx = 256 - (i + 1) * 8;
        out[idx..idx + 8].copy_from_slice(&limb.to_be_bytes());
    }
    out
}

fn mul_mod(a: &[u64; 32], b: &[u64; 32], m: &[u64; 32]) -> [u64; 32] {
    let mut prod = [0u64; 64];
    for i in 0..32 {
        let mut carry = 0u128;
        for j in 0..32 {
            let cur = (prod[i + j] as u128) + (a[i] as u128) * (b[j] as u128) + carry;
            prod[i + j] = cur as u64;
            carry = cur >> 64;
        }
        prod[i + 32] = carry as u64;
    }
    let mut rem = [0u64; 32];
    for bit_idx in (0..4096).rev() {
        let mut carry = (prod[bit_idx / 64] >> (bit_idx % 64)) & 1;
        for limb in &mut rem {
            let next_c = *limb >> 63;
            *limb = (*limb << 1) | carry;
            carry = next_c;
        }
        if carry == 1 || cmp_limbs(&rem, m) >= 0 {
            sub_assign_limbs(&mut rem, m);
        }
    }
    rem
}

fn cmp_limbs(a: &[u64; 32], b: &[u64; 32]) -> i8 {
    for i in (0..32).rev() {
        if a[i] > b[i] {
            return 1;
        } else if a[i] < b[i] {
            return -1;
        }
    }
    0
}

fn sub_assign_limbs(a: &mut [u64; 32], b: &[u64; 32]) {
    let mut borrow = 0u64;
    for i in 0..32 {
        let (d1, b1) = a[i].overflowing_sub(b[i]);
        let (d2, b2) = d1.overflowing_sub(borrow);
        a[i] = d2;
        borrow = (b1 as u64) + (b2 as u64);
    }
}

#[cfg(test)]
#[path = "../tests/unit/rsa_bignum.rs"]
mod tests;
