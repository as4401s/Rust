pub trait Scorer {
  fn score(&self, text: &str) -> i64;
  fn label(&self, points: i64) -> &'static str {
    match points.cmp(&0) {
      std::cmp::Ordering::Less => "negative",
      std::cmp::Ordering::Equal => "tie",
      std::cmp::Ordering::Greater => "positive",
    }
  }
}

pub struct Single;
pub struct Pairs;

fn vote(word: &str) -> i64 {
  match word {
    "great" => 1,
    "slow" => -1,
    _ => 0,
  }
}

impl Scorer for Single {
  fn score(&self, text: &str) -> i64 {
    text.split_whitespace().map(vote).sum()
  }
}

impl Scorer for Pairs {
  fn score(&self, text: &str) -> i64 {
    let mut words = text.split_whitespace().peekable();
    let mut total = 0;
    while let Some(word) = words.next() {
      if word == "not" && words.peek() == Some(&"great") {
        words.next();
        total -= 1;
      } else {
        total += vote(word);
      }
    }
    total
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  #[test]
  fn pair_counts_once() {
    assert_eq!(Single.score("not great"), 1);
    assert_eq!(Pairs.score("not great"), -1);
    assert_eq!(Pairs.score("not great great"), 0);
    assert_eq!(Pairs.score("not great not great"), -2);
  }

  #[test]
  fn other_words_keep_their_turn() {
    assert_eq!(Pairs.score("not slow"), -1);
    assert_eq!(Pairs.score("great not"), 1);
    assert_eq!(Pairs.score("GREAT!"), 0);
    assert_eq!(Pairs.score(""), 0);
  }
}
