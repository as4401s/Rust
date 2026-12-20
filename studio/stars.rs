#[derive(Debug, PartialEq)]
enum Rating {
  Missing,
  Invalid(String),
  Stars(u8),
}

fn rating(input: Option<&str>) -> Rating {
  let Some(text) = input else {
    return Rating::Missing;
  };
  match text.trim().parse::<u8>() {
    Ok(n @ 1..=5) => Rating::Stars(n),
    _ => Rating::Invalid(text.to_owned()),
  }
}

fn main() {
  for input in [None, Some("6"), Some("wow"), Some(" 4 ")] {
    let value = rating(input);
    if let Rating::Stars(n) = value {
      println!("{n} stars");
    } else {
      println!("{value:?}");
    }
  }
  assert_eq!(rating(Some("5")), Rating::Stars(5));
  assert_eq!(rating(Some("0")), Rating::Invalid("0".into()));
}
