fn score(text: &str) -> i64 {
  let mut words = text.split_whitespace().peekable();
  let mut total = 0;
  while let Some(word) = words.next() {
    if word == "not" && words.peek() == Some(&"great") {
      words.next();
      total -= 1;
    } else {
      total += match word { "great" => 1, "slow" => -1, _ => 0 };
    }
  }
  total
}
fn main() {
  assert_eq!(score("not great great"), 0);
  assert_eq!(score("not slow"), -1);
  // Change the expectation above to 1, then add a second pair rule.
}
