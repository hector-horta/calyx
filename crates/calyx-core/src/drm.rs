use crate::be_bytes::{array, be_u16};
use crate::error::{CalyxError, CalyxResult};
use crate::wv_crypto::{
    aes128_cmac, decrypt_aes128_cbc_key, parse_rsa2048_der, rsa_oaep_sha1_decrypt,
    rsa_pss_sha1_sign,
};
use crate::wv_proto::{
    find_all_proto_bytes, find_proto_bytes, find_proto_varint, push_proto_bytes, push_proto_varint,
};
use crate::wvd_builtin::BUILTIN_ANDROID_L3_WVD_B64;
use aes::Aes128;
use aes::cipher::{BlockDecryptMut, KeyIvInit, generic_array::GenericArray};
use base64::{Engine, engine::general_purpose::STANDARD as BASE64};
use sha2::{Digest, Sha256};

type Aes128CbcDec = cbc::Decryptor<Aes128>;

#[derive(Debug, Clone)]
pub struct PsshBox {
    pub raw_bytes: Vec<u8>,
    pub wv_pssh_data: Vec<u8>,
    pub key_ids: Vec<[u8; 16]>,
}

impl PsshBox {
    pub fn from_base64(b64: &str) -> CalyxResult<Self> {
        let clean = b64.trim().rsplit(',').next().unwrap_or(b64.trim());
        if clean.is_empty() {
            return Err(CalyxError::Drm("Empty PSSH Base64 input".to_string()));
        }
        let decoded = BASE64
            .decode(clean)
            .map_err(|e| CalyxError::Drm(format!("Invalid Base64 PSSH: {e}")))?;
        if decoded.len() == 16 {
            let mut kid = [0u8; 16];
            kid.copy_from_slice(&decoded);
            let mut wv_data = vec![0x08, 0x01, 0x12, 0x10];
            wv_data.extend_from_slice(&decoded);
            return Ok(Self {
                raw_bytes: decoded,
                wv_pssh_data: wv_data,
                key_ids: vec![kid],
            });
        }
        if decoded.len() < 32 || decoded.get(4..8) != Some(b"pssh".as_slice()) {
            return Err(CalyxError::Drm(
                "Invalid PSSH box header signature".to_string(),
            ));
        }
        let wv_pssh_data = match decoded.get(32..) {
            Some(data) if !data.is_empty() => data.to_vec(),
            _ => decoded.clone(),
        };
        Ok(Self {
            raw_bytes: decoded,
            wv_pssh_data,
            key_ids: Vec::new(),
        })
    }
}

#[derive(Debug, Clone)]
pub struct WidevineDeviceL3 {
    pub system_id: u32,
    pub security_level: u8,
    pub client_id_blob: Vec<u8>,
    pub rsa_n: Option<[u8; 256]>,
    pub rsa_d: Option<[u8; 256]>,
}

impl WidevineDeviceL3 {
    pub fn builtin() -> CalyxResult<Self> {
        let raw = BASE64
            .decode(BUILTIN_ANDROID_L3_WVD_B64)
            .map_err(|e| CalyxError::Drm(format!("WVD base64: {e}")))?;
        Self::from_wvd_bytes(&raw)
    }

    pub fn from_wvd_bytes(data: &[u8]) -> CalyxResult<Self> {
        let bad_magic = || CalyxError::Drm("Invalid .wvd magic bytes (expected 'WVD')".to_string());
        if data.len() < 12 || !data.starts_with(b"WVD") {
            return Err(bad_magic());
        }
        // v2: version 2 at byte 3, the level at 5, then a length-prefixed
        // private key and a length-prefixed client id.
        if let [_, _, _, 2, _, security_level, _, hi, lo, rest @ ..] = data
            && data.len() >= 600
        {
            let priv_len = u16::from_be_bytes([*hi, *lo]) as usize;
            let (Some(priv_der), Some(cid_len)) = (rest.get(..priv_len), be_u16(rest, priv_len))
            else {
                return Err(CalyxError::Drm("Truncated WVD v2 private key".to_string()));
            };
            let cid_start = priv_len + 2;
            let client_id_blob = rest
                .get(cid_start..cid_start + cid_len as usize)
                .ok_or_else(|| CalyxError::Drm("Truncated WVD v2 client_id_blob".to_string()))?
                .to_vec();
            let (n, d) = parse_rsa2048_der(priv_der)?;
            return Ok(Self {
                system_id: 4464,
                security_level: *security_level,
                client_id_blob,
                rsa_n: Some(n),
                rsa_d: Some(d),
            });
        }
        // v1: the system id at 4..8, the level at 8, the client id after it.
        let [_, _, _, _, s0, s1, s2, s3, security_level, client_id @ ..] = data else {
            return Err(bad_magic());
        };
        Ok(Self {
            system_id: u32::from_be_bytes([*s0, *s1, *s2, *s3]),
            security_level: *security_level,
            client_id_blob: client_id.to_vec(),
            rsa_n: None,
            rsa_d: None,
        })
    }

    pub fn build_license_challenge(&self, pssh: &PsshBox) -> CalyxResult<Vec<u8>> {
        if let (Some(n), Some(d)) = (&self.rsa_n, &self.rsa_d) {
            return Ok(self.build_signed_challenge(pssh, d, n).0);
        }
        if self.client_id_blob.is_empty() {
            return Err(CalyxError::Drm(
                "Empty Widevine L3 client_id_blob".to_string(),
            ));
        }
        let mut hasher = Sha256::new();
        hasher.update(&self.client_id_blob);
        hasher.update(&pssh.raw_bytes);
        Ok(hasher.finalize().to_vec())
    }

    pub fn build_signed_challenge(
        &self,
        pssh: &PsshBox,
        d: &[u8; 256],
        n: &[u8; 256],
    ) -> (Vec<u8>, Vec<u8>) {
        let mut wv_pssh_msg = Vec::new();
        push_proto_bytes(&mut wv_pssh_msg, 1, &pssh.wv_pssh_data);
        push_proto_varint(&mut wv_pssh_msg, 2, 1);
        push_proto_bytes(&mut wv_pssh_msg, 3, b"0102030405060708");
        let mut content_id = Vec::new();
        push_proto_bytes(&mut content_id, 1, &wv_pssh_msg);
        let mut lic_req = Vec::new();
        push_proto_bytes(&mut lic_req, 1, &self.client_id_blob);
        push_proto_bytes(&mut lic_req, 2, &content_id);
        push_proto_varint(&mut lic_req, 3, 1);
        push_proto_varint(&mut lic_req, 4, 1_730_000_000);
        push_proto_varint(&mut lic_req, 6, 21);
        push_proto_varint(&mut lic_req, 7, 123_456_789);
        let sig = rsa_pss_sha1_sign(&lic_req, d, n);
        let mut signed_msg = Vec::new();
        push_proto_varint(&mut signed_msg, 1, 1);
        push_proto_bytes(&mut signed_msg, 2, &lic_req);
        push_proto_bytes(&mut signed_msg, 3, &sig);
        (signed_msg, lic_req)
    }

    pub fn parse_license_response(&self, license_b64: &str) -> CalyxResult<CbcsDecryptor> {
        let raw = BASE64
            .decode(license_b64.trim())
            .map_err(|e| CalyxError::Drm(format!("Invalid license Base64: {e}")))?;
        let (Some(key), Some(iv)) = (array(&raw, 0), array(&raw, 16)) else {
            return Err(CalyxError::Drm(
                "Widevine license payload too short".to_string(),
            ));
        };
        Ok(CbcsDecryptor::new(key, iv))
    }

    pub fn extract_content_key_from_license(
        &self,
        license_b64: &str,
        lic_req_bytes: &[u8],
    ) -> CalyxResult<[u8; 16]> {
        let raw = BASE64
            .decode(license_b64.trim())
            .map_err(|e| CalyxError::Drm(format!("Invalid license Base64: {e}")))?;
        let (Some(n), Some(d)) = (&self.rsa_n, &self.rsa_d) else {
            return array(&raw, 0)
                .ok_or_else(|| CalyxError::Drm("Missing RSA key in WVD".to_string()));
        };
        let lic_msg = find_proto_bytes(&raw, 2)
            .ok_or_else(|| CalyxError::Drm("SignedMessage missing msg".to_string()))?;
        let sess_ct = find_proto_bytes(&raw, 4)
            .or_else(|| find_proto_bytes(&raw, 6))
            .ok_or_else(|| CalyxError::Drm("SignedMessage missing session_key".to_string()))?;
        let ct_arr: [u8; 256] = sess_ct
            .try_into()
            .map_err(|_| CalyxError::Drm("session_key != 256 bytes".to_string()))?;
        let session_key_vec = rsa_oaep_sha1_decrypt(&ct_arr, d, n)?;
        let session_key: [u8; 16] = array(&session_key_vec, 0)
            .ok_or_else(|| CalyxError::Drm("Decrypted session_key < 16 bytes".to_string()))?;
        let mut cmac_input = Vec::with_capacity(lic_req_bytes.len() + 16);
        cmac_input.extend_from_slice(b"\x01ENCRYPTION\x00");
        cmac_input.extend_from_slice(lic_req_bytes);
        cmac_input.extend_from_slice(&[0x00, 0x00, 0x00, 0x80]);
        let enc_key = aes128_cmac(&session_key, &cmac_input);
        for container in find_all_proto_bytes(&lic_msg, 3) {
            if find_proto_varint(&container, 4) == Some(2)
                && let (Some(iv_b), Some(key_ct)) = (
                    find_proto_bytes(&container, 2),
                    find_proto_bytes(&container, 3),
                )
                && let Some(iv) = array(&iv_b, 0)
            {
                return decrypt_aes128_cbc_key(&enc_key, &iv, &key_ct);
            }
        }
        Err(CalyxError::Drm(
            "No CONTENT key found in Widevine license".to_string(),
        ))
    }
}

pub struct CbcsDecryptor {
    pub content_key: [u8; 16],
    pub iv: [u8; 16],
}

impl CbcsDecryptor {
    pub fn new(content_key: [u8; 16], iv: [u8; 16]) -> Self {
        Self { content_key, iv }
    }

    pub fn decrypt_sample_in_place(
        &self,
        sample: &mut [u8],
        crypt_byte_block: usize,
        skip_byte_block: usize,
    ) -> CalyxResult<()> {
        if sample.len() < 16 {
            return Ok(());
        }
        let mut cipher = Aes128CbcDec::new(&self.content_key.into(), &self.iv.into());
        let pattern_len = (crypt_byte_block + skip_byte_block).max(1);
        for (block_idx, block) in sample.as_chunks_mut::<16>().0.iter_mut().enumerate() {
            if skip_byte_block == 0 || (block_idx % pattern_len) < crypt_byte_block {
                cipher.decrypt_block_mut(GenericArray::from_mut_slice(block));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "../tests/unit/drm.rs"]
mod tests;
