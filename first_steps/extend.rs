fn extend(review: &mut String) {
  review.push_str(" great");
}

fn main() {
  let mut review = String::from("great but slow");
  let before = &review;
  println!("{before}");
  extend(&mut review);
  // Try moving println!("{before}") here to make the two borrows overlap.
  println!("{review}");
  assert_eq!(review, "great but slow great");
}
