fn main() {
  let cells = [1, 0, -1, 1, 0, 1];
  let mut total = 0;
  let mut seen = 0;
  for vote in cells {
    if vote == 0 {
      continue;
    }
    total += vote;
    seen += 1;
    if total == 2 {
      break;
    }
  }
  println!("{seen} votes, total {total}");
  assert_eq!((seen, total), (4, 2));
}
