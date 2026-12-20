fn twice<F: FnMut() -> i32>(mut f: F) -> (i32, i32) {
  (f(), f())
}

fn main() {
  let threshold = 2;
  let read = || threshold;
  assert_eq!(twice(read), (2, 2));

  let mut count = 0;
  let advance = || {
    count += 1;
    count
  };
  assert_eq!(twice(advance), (1, 2));
  assert_eq!(count, 2);

  let title = String::from("Orbit");
  let greet = move || title.len();
  assert_eq!((greet(), greet()), (5, 5));

  let ticket = String::from("A4");
  let issue = move || ticket;
  assert_eq!(issue(), "A4");
  println!("two reads, two writes, one ticket");
}
