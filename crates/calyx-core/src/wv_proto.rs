//! The few protobuf wire-format helpers the Widevine license exchange needs.

pub(crate) fn push_proto_varint(out: &mut Vec<u8>, field: u32, mut val: u64) {
    out.push(((field << 3) as u8) & 0xF8);
    while val >= 0x80 {
        out.push(((val as u8) & 0x7F) | 0x80);
        val >>= 7;
    }
    out.push(val as u8);
}

pub(crate) fn push_proto_bytes(out: &mut Vec<u8>, field: u32, bytes: &[u8]) {
    out.push(((field << 3) | 2) as u8);
    let mut len = bytes.len();
    while len >= 0x80 {
        out.push(((len as u8) & 0x7F) | 0x80);
        len >>= 7;
    }
    out.push(len as u8);
    out.extend_from_slice(bytes);
}

fn read_varint(buf: &[u8], mut pos: usize) -> Option<(u64, usize)> {
    let mut val = 0u64;
    let mut shift = 0u32;
    while shift < 64 {
        let &b = buf.get(pos)?;
        pos += 1;
        val |= ((b & 0x7F) as u64) << shift;
        if (b & 0x80) == 0 {
            return Some((val, pos));
        }
        shift += 7;
    }
    None
}

pub(crate) fn find_proto_bytes(buf: &[u8], target_field: u32) -> Option<Vec<u8>> {
    find_all_proto_bytes(buf, target_field).into_iter().next()
}

pub(crate) fn find_all_proto_bytes(buf: &[u8], target_field: u32) -> Vec<Vec<u8>> {
    let mut out = Vec::new();
    let mut pos = 0usize;
    while let Some((tag, p1)) = read_varint(buf, pos) {
        let field = (tag >> 3) as u32;
        let wire = (tag & 7) as u8;
        match wire {
            0 => {
                let Some((_, p2)) = read_varint(buf, p1) else {
                    break;
                };
                pos = p2;
            }
            1 => pos = p1 + 8,
            2 => {
                let Some((len, p2)) = read_varint(buf, p1) else {
                    break;
                };
                let end = p2.saturating_add(len as usize);
                let Some(bytes) = buf.get(p2..end) else {
                    break;
                };
                if field == target_field {
                    out.push(bytes.to_vec());
                }
                pos = end;
            }
            5 => pos = p1 + 4,
            _ => break,
        }
    }
    out
}

pub(crate) fn find_proto_varint(buf: &[u8], target_field: u32) -> Option<u64> {
    let mut pos = 0usize;
    while let Some((tag, p1)) = read_varint(buf, pos) {
        let field = (tag >> 3) as u32;
        let wire = (tag & 7) as u8;
        match wire {
            0 => {
                let (val, p2) = read_varint(buf, p1)?;
                if field == target_field {
                    return Some(val);
                }
                pos = p2;
            }
            1 => pos = p1 + 8,
            2 => {
                let (len, p2) = read_varint(buf, p1)?;
                pos = p2.saturating_add(len as usize);
            }
            5 => pos = p1 + 4,
            _ => break,
        }
    }
    None
}
