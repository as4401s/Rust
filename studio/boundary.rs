fn pair(bytes: &[u8], start: usize) -> Option<u16> {
  let part = bytes.get(start..)?.get(..2)?;
  Some(u16::from_be_bytes([part[0], part[1]]))
}

fn main() {
  let bytes = [1, 2, 3];
  assert_eq!(pair(&bytes, 0), Some(258));
  assert_eq!(pair(&bytes, 1), Some(515));
  assert_eq!(pair(&bytes, 2), None);
  assert_eq!(pair(&bytes, usize::MAX), None);
  println!("{:?}", pair(&bytes, 0));
}
