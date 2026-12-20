struct Caption<'a> {
  text: &'a str,
}

fn prefix<'a>(line: &'a str, marker: &str) -> &'a str {
  match line.split_once(marker) {
    Some((head, _)) => head,
    None => line,
  }
}

fn main() {
  let source = String::from("Orbit / 2026");
  let caption;
  {
    let separator = String::from(" / ");
    caption = Caption { text: prefix(&source, &separator) };
  }
  assert_eq!(caption.text, "Orbit");
  println!("{}", caption.text);
}
