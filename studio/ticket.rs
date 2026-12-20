mod cinema {
  #[derive(Debug, PartialEq)]
  pub struct Seats(u16);

  impl Seats {
    pub fn new(count: u16) -> Option<Self> {
      if count == 0 { None } else { Some(Self(count)) }
    }

    pub fn reserve(&mut self, n: u16) -> bool {
      if n > self.0 { return false; }
      self.0 -= n;
      true
    }

    pub fn remaining(&self) -> u16 { self.0 }
  }
}
use cinema::Seats;
fn main() {
  assert_eq!(Seats::new(0), None);
  let mut row = Seats::new(4).unwrap();
  assert!(row.reserve(3));
  assert!(!row.reserve(2));
  assert_eq!(row.remaining(), 1);
  println!("{} left", row.remaining());
}
