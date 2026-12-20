#[derive(Debug, PartialEq)]
pub struct Review<'a> {
  pub id: u32,
  pub text: &'a str,
}

#[derive(Debug, PartialEq)]
pub enum Problem {
  MissingTab,
  BadId,
  EmptyText,
  ExtraTab,
}

pub fn parse(line: &str) -> Result<Review<'_>, Problem> {
  let (id, text) = line.split_once('\t')
    .ok_or(Problem::MissingTab)?;
  let id = id.trim().parse().map_err(|_| Problem::BadId)?;
  if text.contains('\t') {
    return Err(Problem::ExtraTab);
  }
  let text = text.trim();
  if text.is_empty() {
    return Err(Problem::EmptyText);
  }
  Ok(Review { id, text })
}

#[cfg(test)]
mod tests {
  use super::*;
  #[test]
  fn one_valid_row() {
    let r = parse("42\t great ").unwrap();
    assert_eq!((r.id, r.text), (42, "great"));
  }

  #[test]
  fn invalid_rows() {
    assert_eq!(parse("123"), Err(Problem::MissingTab));
    assert_eq!(parse("z\tgreat"), Err(Problem::BadId));
    assert_eq!(parse("1\t "), Err(Problem::EmptyText));
    assert_eq!(parse("1\tgreat\tslow"), Err(Problem::ExtraTab));
  }
}
