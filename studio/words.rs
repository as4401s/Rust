fn clean(word: &str) -> String {
  word.to_lowercase().chars()
    .filter(|c| c.is_alphanumeric()).collect()
}

fn separate(text: &str) -> Vec<String> {
  text.split(|c: char| !c.is_alphanumeric())
    .filter(|s| !s.is_empty())
    .map(str::to_lowercase)
    .collect()
}

fn main() {
  assert_eq!(clean("not-great"), "notgreat");
  assert_eq!(separate("not-great!!"), ["not", "great"]);
  assert_eq!(separate("42"), ["42"]);
  assert_eq!(separate("can't"), ["can", "t"]);
  println!("{:?}", separate("Not-great, Orbit!"));
}
