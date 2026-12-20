// Tests
// In desk, run cargo run --bin lab09.






use std::fmt;


#[derive(Debug, PartialEq)]
enum RowError {
  Empty,
  BadNumber(String),
}


impl fmt::Display for RowError {
  fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
    match self {
      RowError::Empty => write!(f, "the row is empty"),
      RowError::BadNumber(text) => write!(f, "'{text}' is not a number"),
    }
  }
}


fn parse_row(line: &str) -> Result<Vec<f64>, RowError> {
  if line.trim().is_empty() {
    return Err(RowError::Empty);
  }
  let mut numbers = Vec::new();
  for piece in line.split(',') {
    let value: f64 = piece
      .trim()
      .parse()
      .map_err(|_| RowError::BadNumber(piece.trim().to_string()))?;
    numbers.push(value);
  }
  Ok(numbers)
}


fn row_mean(line: &str) -> Result<f64, RowError> {
  let numbers = parse_row(line)?;
  Ok(numbers.iter().sum::<f64>() / numbers.len() as f64)
}

fn main() {
  for line in ["1.5, 2.0, 3.5", "1.5, oops, 3.5", ""] {
    match row_mean(line) {
      Ok(mean) => println!("row '{line}' has mean {mean:.2}"),
      Err(error) => println!("row '{line}' failed: {error}"),
    }
  }
}


#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn mean_of_a_good_row() {
    assert_eq!(row_mean("2, 4, 6"), Ok(4.0));
  }

  #[test]
  fn bad_number_is_reported() {
    assert_eq!(parse_row("1, x"), Err(RowError::BadNumber("x".to_string())));
  }

  #[test]
  fn empty_row_is_reported() {
    assert_eq!(parse_row("  "), Err(RowError::Empty));
  }
}
