fn count(values: Vec<i32>) {
  println!("{}", values.len());
}
fn main() {
  let values = vec![1, 2, 3];
  count(values);
  count(values);
}
