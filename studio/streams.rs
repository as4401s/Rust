fn main() {
  let mut data = vec![3, 5, 8];
  let saved: Vec<_> = data.iter().take(2).copied().collect();
  for x in data.iter_mut() {
    *x += 1;
  }
  assert_eq!(saved, [3, 5]);
  assert_eq!(data, [4, 6, 9]);
  let mut steps = 0;
  let first = data.into_iter()
    .inspect(|_| steps += 1)
    .find(|x| *x > 5);
  println!("{first:?} after {steps} steps");
  assert_eq!(first, Some(6));
  assert_eq!(steps, 2);
}
