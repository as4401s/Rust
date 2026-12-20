#[derive(Debug, PartialEq)]
enum Problem {
  Empty,
  Column(usize, String),
}

fn row(line: &str) -> Result<Vec<f64>, Problem> {
  if line.trim().is_empty() { return Err(Problem::Empty); }
  line.split(',').enumerate().map(|(i, part)| {
    let n = part.trim().parse::<f64>()
      .map_err(|_| Problem::Column(i + 1, part.into()))?;
    if !n.is_finite() {
      return Err(Problem::Column(i + 1, part.into()));
    }
    Ok(n)
  }).collect()
}

fn main() {
  assert_eq!(row("1, 2"), Ok(vec![1.0, 2.0]));
  assert_eq!(row("  "), Err(Problem::Empty));
  assert_eq!(row("1,,3"), Err(Problem::Column(2, "".into())));
  assert!(row("NaN").is_err());
  println!("{:?}", row("1,bad,also_bad"));
}
