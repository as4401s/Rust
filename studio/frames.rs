struct Pairs {
  next: u8,
  end: u8,
}

impl Iterator for Pairs {
  type Item = (u8, u8);
  fn next(&mut self) -> Option<Self::Item> {
    if self.next >= self.end { return None; }
    let a = self.next;
    self.next += 1;
    Some((a, self.next))
  }
}

fn windows(end: u8) -> impl Iterator<Item = (u8, u8)> {
  Pairs { next: 0, end }
}

fn dot<const N: usize>(a: [i32; N], b: [i32; N]) -> i32 {
  a.into_iter().zip(b).map(|(x, y)| x * y).sum()
}

fn main() {
  let pairs: Vec<_> = windows(3).collect();
  assert_eq!(pairs, [(0, 1), (1, 2), (2, 3)]);
  assert_eq!(windows(0).count(), 0);
  assert_eq!(dot([2, 3], [4, 5]), 23);
  println!("{pairs:?}");
}
