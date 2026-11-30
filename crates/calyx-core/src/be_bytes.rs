//! Bounds-checked reads from untrusted bytes (MP4 boxes, licences, cookie
//! files): a read past the end is `None`, never a panic.

/// The `N` bytes at `off`, or `None` when they run past the end.
pub(crate) fn array<const N: usize>(buf: &[u8], off: usize) -> Option<[u8; N]> {
    buf.get(off..off.checked_add(N)?)?.try_into().ok()
}

/// Big-endian `u16` at `off`.
pub(crate) fn be_u16(buf: &[u8], off: usize) -> Option<u16> {
    array(buf, off).map(u16::from_be_bytes)
}

/// Big-endian `u32` at `off`.
pub(crate) fn be_u32(buf: &[u8], off: usize) -> Option<u32> {
    array(buf, off).map(u32::from_be_bytes)
}

/// Little-endian `u32` at `off`.
pub(crate) fn le_u32(buf: &[u8], off: usize) -> Option<u32> {
    array(buf, off).map(u32::from_le_bytes)
}

#[cfg(test)]
#[path = "../tests/unit/be_bytes.rs"]
mod tests;
