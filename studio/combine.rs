fn price(raw: Option<&str>) -> Result<Option<u16>, String> {
  raw.map(|s| {
    s.trim().parse::<u16>()
      .map_err(|_| format!("bad price {s}"))
  }).transpose()
}

fn main() {
  assert_eq!(price(None), Ok(None));
  assert_eq!(price(Some("12")), Ok(Some(12)));
  assert!(price(Some("free")).is_err());
  let discount = Some(" 3 ");
  let amount = discount.and_then(|s| s.trim().parse::<u16>().ok());
  assert_eq!(amount.unwrap_or(0), 3);
  println!("{:?}", price(Some("free")));
}
