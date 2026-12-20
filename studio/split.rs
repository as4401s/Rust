fn main() {
  let mut seats = [10, 20, 30, 40];
  let (left, right) = seats.split_at_mut(2);
  left[1] -= 3;
  right[0] += 3;
  println!("{left:?} | {right:?}");
  assert_eq!(seats, [10, 17, 33, 40]);
  let middle = &seats[1..3];
  assert_eq!(middle, &[17, 33]);
  assert_eq!(seats.get(4), None);
}
