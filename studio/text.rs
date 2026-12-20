fn main() {
  let film = "café";
  println!("{:?}", film.as_bytes());
  assert_eq!(film.len(), 5);
  assert_eq!(film.chars().count(), 4);
  assert_eq!(film.get(0..4), None);
  assert_eq!(film.get(0..3), Some("caf"));
  assert_eq!(film.get(3..), Some("é"));
  let other = "cafe\u{301}";
  assert_eq!(other.chars().count(), 5);
  assert_ne!(film, other);
  for (offset, ch) in film.char_indices() {
    println!("{offset}: {ch}");
  }
}
