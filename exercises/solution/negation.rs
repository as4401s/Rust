fn score(text: &str) -> i64 {
  let mut words = text.split_whitespace().peekable();
  let mut total = 0;
  while let Some(word) = words.next() {
    total += match (word, words.peek().copied()) {
      ("not", Some("great")) => { words.next(); -1 }
      ("not", Some("slow")) => { words.next(); 1 }
      ("great", _) => 1,
      ("slow", _) => -1,
      _ => 0,
    };
  }
  total
}

fn main() {
  for (text, expected) in [("not slow", 1), ("not slow great", 2),
      ("not slow not great", 0), ("great not", 1), ("not great great", 0)] {
    assert_eq!(score(text), expected);
    println!("{text} -> {expected}");
  }
}
