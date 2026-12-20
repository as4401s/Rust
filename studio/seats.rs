fn groups(people: u32, seats: u32) -> Option<u32> {
  if seats == 0 {
    return None;
  }
  let full = people / seats;
  let extra = if people % seats == 0 { 0 } else { 1 };
  Some(full + extra)
}

fn main() {
  assert_eq!(groups(9, 4), Some(3));
  assert_eq!(groups(8, 4), Some(2));
  assert_eq!(groups(0, 4), Some(0));
  assert_eq!(groups(9, 0), None);
  println!("{:?}", groups(9, 4));
}
