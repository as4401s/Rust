use workshop::score;
trait Scorer { fn points(&self, text: &str) -> i32; }
struct Votes;
struct Words;

impl Scorer for Votes {
  fn points(&self, text: &str) -> i32 { score(text) }
}
impl Scorer for Words {
  fn points(&self, text: &str) -> i32 { text.split_whitespace().count() as i32 }
}
fn run<T: Scorer>(rule: &T, text: &str) -> i32 { rule.points(text) }
fn main() {
  let review = "great but slow";
  assert_eq!(run(&Votes, review), 0);
  assert_eq!(run(&Words, review), 3);
  for rule in [&Votes as &dyn Scorer, &Words] {
    println!("{}", rule.points(review));
  }
}
