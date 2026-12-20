use std::hint::black_box;
use std::time::Instant;

include!("../src/weights.rs");

#[derive(Clone, Copy, Debug, PartialEq)]
enum Token { Pad, Other, Great, Slow }

type Row = [Token; 4];

fn encode(text: &str) -> Result<Row, &'static str> {
  let mut row = [Token::Pad; 4];
  for (i, word) in text.split_whitespace().enumerate() {
    let slot = row.get_mut(i).ok_or("too long")?;
    *slot = match word {
      "great" => Token::Great,
      "slow" => Token::Slow,
      _ => Token::Other,
    };
  }
  if row[0] == Token::Pad { return Err("empty"); }
  Ok(row)
}

fn embedding(token: Token) -> Option<[f32; 2]> {
  match token {
    Token::Pad => None,
    Token::Other => Some([0., 0.]),
    Token::Great => Some([1., 0.]),
    Token::Slow => Some([0., 1.]),
  }
}

fn features(row: &Row) -> Option<[f32; 2]> {
  let mut sum = [0., 0.];
  let mut count = 0;
  for [a, b] in row.iter().copied().filter_map(embedding) {
    sum[0] += a;
    sum[1] += b;
    count += 1;
  }
  if count == 0 { return None; }
  Some([sum[0] / count as f32, sum[1] / count as f32])
}

fn predict(text: &str) -> Result<f32, &'static str> {
  let row = encode(text)?;
  let [a, b] = features(&row).ok_or("empty")?;
  Ok(a * GREAT as f32 + b * SLOW as f32)
}

fn batch(reviews: &[&str]) -> Vec<Result<f32, &'static str>> {
  reviews.iter().map(|text| predict(text)).collect()
}

fn measure(reviews: &[&str]) {
  const RUNS: usize = 10_000;
  for _ in 0..100 { black_box(batch(reviews)); }
  let start = Instant::now();
  for _ in 0..RUNS { black_box(batch(black_box(reviews))); }
  let elapsed = start.elapsed().as_secs_f64();
  let requests = RUNS * reviews.len();
  eprintln!("{requests} requests in {elapsed:.6} s");
}

fn main() {
  let reviews = ["great", "great but", "slow", "", "not great"];
  for (text, answer) in reviews.iter().zip(batch(&reviews)) {
    match answer {
      Ok(score) => println!("{text}\t{score:.6}"),
      Err(reason) => println!("{text}\t{reason}"),
    }
  }
  if std::env::args().nth(1).as_deref() == Some("bench") {
    measure(&reviews);
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn padding_and_unknown_words_are_different() {
    assert_eq!(predict("great"), Ok(1.0));
    assert_eq!(predict("great but"), Ok(0.5));
    assert_eq!(predict("great great slow slow"), Ok(0.0));
    assert_eq!(features(&[Token::Pad; 4]), None);
  }

  #[test]
  fn invalid_rows_do_not_shift_the_batch() {
    let output = batch(&["great", "  ", "slow"]);
    assert_eq!(output, [Ok(1.0), Err("empty"), Ok(-1.0)]);
    assert_eq!(predict("one two three four five"), Err("too long"));
  }

  #[test]
  fn agreement_does_not_guarantee_meaning() {
    assert_eq!(predict("great slow"), predict("slow great"));
    assert_eq!(predict("not great"), Ok(0.5));
    assert_eq!(predict("Great!"), Ok(0.0));
  }
}
