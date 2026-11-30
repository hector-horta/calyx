use crate::be_bytes::{array, be_u16, be_u32};
use crate::drm::CbcsDecryptor;
use crate::error::{CalyxError, CalyxResult};
use aes::Aes128;
use ctr::cipher::{KeyIvInit, StreamCipher};

type Aes128Ctr = ctr::Ctr128BE<Aes128>;

pub const DEFAULT_PREFETCH_KEY: [u8; 16] = [
    0x32, 0xb8, 0xad, 0xe1, 0x76, 0x9e, 0x26, 0xb1, 0xff, 0xb8, 0x98, 0x63, 0x52, 0x79, 0x3f, 0xc6,
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mp4BoxHeader {
    pub box_type: [u8; 4],
    pub offset: usize,
    pub payload_offset: usize,
    pub size: usize,
}

pub fn scan_mp4_boxes(data: &[u8]) -> Vec<Mp4BoxHeader> {
    let mut boxes = Vec::new();
    let mut cursor = 0usize;

    while let (Some(raw_size), Some(box_type)) = (be_u32(data, cursor), array(data, cursor + 4)) {
        let raw_size = raw_size as usize;
        let box_size = if raw_size == 0 {
            data.len() - cursor
        } else if raw_size < 8 || cursor + raw_size > data.len() {
            break;
        } else {
            raw_size
        };

        boxes.push(Mp4BoxHeader {
            box_type,
            offset: cursor,
            payload_offset: cursor + 8,
            size: box_size,
        });

        cursor += box_size;
    }
    boxes
}

pub fn decrypt_apple_fmp4_stream(
    stream: &mut [u8],
    track_key: &[u8; 16],
    use_cenc: bool,
) -> CalyxResult<usize> {
    let is_cenc = use_cenc || stream.windows(4).any(|w| w == b"senc" || w == b"cenc");
    if !is_cenc {
        let cbcs = CbcsDecryptor::new(*track_key, [0u8; 16]);
        return decrypt_fmp4_segment_in_place(stream, &cbcs);
    }
    let boxes = scan_mp4_boxes(stream);
    let mut decrypted_samples = 0usize;
    let mut idx = 0usize;
    while let Some(moof) = boxes.get(idx) {
        let Some(mdat_box) = boxes
            .get(idx + 1)
            .filter(|m| &moof.box_type == b"moof" && &m.box_type == b"mdat")
        else {
            idx += 1;
            continue;
        };
        idx += 2;
        let Some(moof_slice) = stream.get(moof.offset..moof.offset + moof.size) else {
            continue;
        };
        let (_desc_index, sizes, ivs, all_subs) = parse_moof_cenc_meta(moof_slice);
        let Some(mdat) = stream.get_mut(mdat_box.payload_offset..mdat_box.offset + mdat_box.size)
        else {
            continue;
        };
        let mut pos = 0usize;
        for (s_idx, &sz) in sizes.iter().enumerate() {
            if sz == 0 || pos + sz > mdat.len() {
                break;
            }
            let iv = ivs.get(s_idx).copied().unwrap_or([0u8; 16]);
            let mut cipher = Aes128Ctr::new(track_key.into(), (&iv).into());
            if let Some(subs) = all_subs.get(s_idx).filter(|s| !s.is_empty()) {
                let mut sub_pos = pos;
                for &(clear, prot) in subs {
                    sub_pos += clear as usize;
                    let p = prot as usize;
                    if let Some(protected) = mdat.get_mut(sub_pos..sub_pos + p) {
                        cipher.apply_keystream(protected);
                        sub_pos += p;
                    }
                }
            } else if let Some(sample) = mdat.get_mut(pos..pos + sz) {
                cipher.apply_keystream(sample);
            }
            pos += sz;
            decrypted_samples += 1;
        }
    }
    strip_enca_protection_atoms(stream);
    Ok(decrypted_samples)
}

/// (sample description index, sample sizes, per-sample IVs, per-sample
/// subsample (clear, encrypted) byte ranges) of one `moof` box.
type CencMeta = (u32, Vec<usize>, Vec<[u8; 16]>, Vec<Vec<(u16, u32)>>);

/// The 24 flag bits of a full box (after its version byte).
fn box_flags(payload: &[u8]) -> u32 {
    be_u32(payload, 0).unwrap_or(0) & 0x00FF_FFFF
}

fn parse_moof_cenc_meta(moof: &[u8]) -> CencMeta {
    let mut desc_index = 2u32;
    let mut default_size = 0usize;
    let mut sizes = Vec::new();
    let mut raw_senc: Option<&[u8]> = None;

    for b in scan_mp4_boxes(moof.get(8..).unwrap_or(&[])) {
        if &b.box_type != b"traf" {
            continue;
        }
        let Some(traf) = moof.get(8 + b.offset..8 + b.offset + b.size) else {
            continue;
        };
        for tb in scan_mp4_boxes(traf.get(8..).unwrap_or(&[])) {
            let Some(payload) = traf.get(8 + tb.payload_offset..8 + tb.offset + tb.size) else {
                continue;
            };
            if &tb.box_type == b"tfhd" && payload.len() >= 8 {
                let flags = box_flags(payload);
                let mut off = 8usize;
                if flags & 0x01 != 0 {
                    off += 8;
                }
                if flags & 0x02 != 0
                    && let Some(v) = be_u32(payload, off)
                {
                    desc_index = v;
                    off += 4;
                }
                if flags & 0x08 != 0 {
                    off += 4;
                }
                if flags & 0x10 != 0
                    && let Some(v) = be_u32(payload, off)
                {
                    default_size = v as usize;
                }
            } else if &tb.box_type == b"trun" && payload.len() >= 8 {
                let flags = box_flags(payload);
                let count = be_u32(payload, 4).unwrap_or(0) as usize;
                let mut off = 8usize;
                if flags & 0x01 != 0 {
                    off += 4;
                }
                if flags & 0x04 != 0 {
                    off += 4;
                }
                for _ in 0..count.min(4096) {
                    if flags & 0x100 != 0 {
                        off += 4;
                    }
                    let sz = match be_u32(payload, off).filter(|_| flags & 0x200 != 0) {
                        Some(v) => {
                            off += 4;
                            v as usize
                        }
                        None => default_size,
                    };
                    if flags & 0x400 != 0 {
                        off += 4;
                    }
                    if flags & 0x800 != 0 {
                        off += 4;
                    }
                    sizes.push(sz);
                }
            } else if &tb.box_type == b"senc" {
                raw_senc = Some(payload);
            }
        }
    }
    let mut ivs = Vec::with_capacity(sizes.len());
    let mut all_subs = Vec::with_capacity(sizes.len());
    if let Some(senc) = raw_senc
        && let Some(body) = senc.get(8..)
    {
        let has_sub = (box_flags(senc) & 0x02) != 0;
        let mut off = 0usize;
        for _ in 0..sizes.len() {
            let Some(iv8) = array::<8>(body, off) else {
                break;
            };
            // An 8-byte IV fills the first half of the 16-byte counter block.
            ivs.push((u128::from(u64::from_be_bytes(iv8)) << 64).to_be_bytes());
            off += 8;
            let mut subs = Vec::new();
            if has_sub && let Some(sub_cnt) = be_u16(body, off) {
                off += 2;
                for _ in 0..sub_cnt {
                    let (Some(clear), Some(prot)) = (be_u16(body, off), be_u32(body, off + 2))
                    else {
                        break;
                    };
                    subs.push((clear, prot));
                    off += 6;
                }
            }
            all_subs.push(subs);
        }
    }
    (desc_index, sizes, ivs, all_subs)
}

pub fn decrypt_fmp4_segment_in_place(
    segment: &mut [u8],
    decryptor: &CbcsDecryptor,
) -> CalyxResult<usize> {
    if segment.len() < 16 {
        return Err(CalyxError::Drm("fMP4 segment too small".to_string()));
    }

    strip_enca_protection_atoms(segment);
    let boxes = scan_mp4_boxes(segment);
    let mut decrypted_mdat_count = 0usize;

    for box_header in &boxes {
        if &box_header.box_type == b"mdat" {
            let end = box_header.offset + box_header.size;
            if box_header.payload_offset < end
                && let Some(mdat) = segment.get_mut(box_header.payload_offset..end)
            {
                decryptor.decrypt_sample_in_place(mdat, 1, 0)?;
                decrypted_mdat_count += 1;
            }
        }
    }

    Ok(decrypted_mdat_count)
}

pub fn strip_enca_protection_atoms(buffer: &mut [u8]) {
    let limit = buffer
        .windows(4)
        .position(|w| w == b"mdat")
        .unwrap_or(buffer.len());
    if limit < 8 {
        return;
    }
    for i in 0..limit.saturating_sub(4) {
        let Some(tag) = buffer.get_mut(i..i + 4) else {
            break;
        };
        if *tag == *b"enca" {
            tag.copy_from_slice(b"mp4a");
        } else if *tag == *b"sinf" || *tag == *b"senc" {
            tag.copy_from_slice(b"free");
        }
    }
}

#[cfg(test)]
#[path = "../tests/unit/fmp4.rs"]
mod tests;
