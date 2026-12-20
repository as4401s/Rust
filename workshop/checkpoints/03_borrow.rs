fn vote(word: &str) -> i32 {
  match word {
    "great" => 1,
    "slow" => -1,
    _ => 0,
  }
}

fn score(text: &str) -> i32 {
  let mut total = 0;
  for word in text.split_whitespace() {
    total += vote(word);
  }
  total
}

fn main() {
  let mut review = String::from("great but slow");
  let points = score(&review);
  println!("{review} = {points}");
  review.push_str(" great");
  println!("{review} = {}", score(&review));
}
