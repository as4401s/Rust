fn largest<T: Ord>(items: &[T]) -> Option<&T> {
  let (mut best, rest) = items.split_first()?;
  for item in rest {
    if item > best {
      best = item;
    }
  }
  Some(best)
}

fn main() {
  let films = [String::from("Orbit"), String::from("Wave")];
  let best = largest(&films).unwrap();
  assert_eq!(best, "Wave");
  assert_eq!(largest::<String>(&[]), None);
  println!("{} comes last", best);
}
