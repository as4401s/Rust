fn dot(a: &[i32], b: &[i32]) -> Option<i32> {
  if a.len() != b.len() {
    return None;
  }
  Some(a.iter().zip(b).map(|(x, y)| x * y).sum())
}

fn main() {
  let a = [2, 3];
  let b = [4];
  let zipped: i32 = a.iter().zip(b).map(|(x, y)| x * y).sum();
  println!("unchecked = {zipped}, checked = {:?}", dot(&a, &b));
  assert_eq!(zipped, 8);
  assert_eq!(dot(&a, &b), None);
  assert_eq!(dot(&a, &[4, 5]), Some(23));
  assert_eq!(dot(&[], &[]), Some(0));
}
