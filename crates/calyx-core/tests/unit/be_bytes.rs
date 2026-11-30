use super::*;

#[test]
fn reads_inside_the_buffer() {
    let buf = [0x12, 0x34, 0x56, 0x78, 0x9a];
    assert_eq!(array::<2>(&buf, 3), Some([0x78, 0x9a]));
    assert_eq!(be_u16(&buf, 0), Some(0x1234));
    assert_eq!(be_u32(&buf, 1), Some(0x3456_789a));
    assert_eq!(le_u32(&buf, 0), Some(0x7856_3412));
}

#[test]
fn a_read_past_the_end_is_none() {
    let buf = [1, 2, 3];
    assert_eq!(be_u32(&buf, 0), None);
    assert_eq!(be_u16(&buf, 2), None);
    assert_eq!(array::<1>(&buf, 3), None);
    assert_eq!(array::<4>(&buf, usize::MAX), None);
}
