fn main() {
  let view;
  {
    let label = String::from("old");
    view = &label;
  }
  println!("{view}");
}
