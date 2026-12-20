use workshop::{score, classify};

fn main() {
  let review = match std::env::args().nth(1) {
    Some(text) => text,
    None => String::from("great but slow"),
  };
  println!("{review} -> {:?}", classify(score(&review)));
}
