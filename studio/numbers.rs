fn main() {
  let count = 300_u16;
  let narrow = count as u8;
  let checked = u8::try_from(count);
  assert_eq!(narrow, 44);
  assert!(checked.is_err());
  let larger = u16::from(narrow);
  println!("{count} -> {narrow} -> {larger}");
  assert_eq!(255_u8.checked_add(1), None);
  assert_eq!(255_u8.saturating_add(1), 255);
  assert_eq!(255_u8.wrapping_add(1), 0);
  let half = 5 / 2;
  let exact = f64::from(5) / 2.0;
  println!("{half} and {exact}");
}
