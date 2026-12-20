fn main() {
  let first_owner = String::from("tensor");
  let second_owner = first_owner;
  println!("{first_owner}");
  println!("{second_owner}");
}
