pub mod row;
pub mod rules;

use rules::Scorer;
use std::io::{self, BufRead, Write};

/// Write one report line per accepted review.
///
/// The first invalid line stops this run. Earlier output is kept.
///
/// ```rust
/// use reel::{report, rules::Pairs};
/// let mut output = Vec::new();
/// let n = report("7\tnot great\n".as_bytes(), &mut output, &Pairs)?;
/// assert_eq!(n, 1);
/// assert_eq!(output, b"7\t-1\tnegative\n");
/// # Ok::<(), std::io::Error>(())
/// ```
pub fn report<R: BufRead, W: Write, S: Scorer + ?Sized>(
  reader: R,
  mut out: W,
  rule: &S,
) -> io::Result<usize> {
  let mut count = 0;
  for (index, line) in reader.lines().enumerate() {
    let line = line?;
    let review = row::parse(&line).map_err(|problem| {
      let at = index + 1;
      let msg = format!("line {at} – {problem:?}");
      io::Error::new(io::ErrorKind::InvalidData, msg)
    })?;
    let points = rule.score(review.text);
    let id = review.id;
    let label = rule.label(points);
    writeln!(out, "{id}\t{points}\t{label}")?;
    count += 1;
  }
  out.flush()?;
  Ok(count)
}
