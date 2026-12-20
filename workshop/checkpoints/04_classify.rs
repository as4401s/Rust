const GREAT: i32 = 1;
const SLOW: i32 = -1;

fn vote(word: &str) -> i32 {
  match word {
    "great" => GREAT,
    "slow" => SLOW,
    _ => 0,
  }
}

pub fn score(text: &str) -> i32 {
  let mut total = 0;
  for word in text.split_whitespace() {
    total += vote(word);
  }
  total
}

#[derive(Debug, PartialEq)]
pub enum Verdict { Positive, Negative, Tie }

pub fn classify(points: i32) -> Verdict {
  if points > 0 { Verdict::Positive }
  else if points < 0 { Verdict::Negative }
  else { Verdict::Tie }
}

#[test]
fn tied_score() {
  assert_eq!(classify(0), Verdict::Tie);
  assert_eq!(score(""), 0);
  assert_eq!(score("great great slow"), 1);
}

fn main() {
  let review = match std::env::args().nth(1) {
    Some(text) => text,
    None => String::from("great but slow"),
  };
  println!("{review} -> {:?}", classify(score(&review)));
}
