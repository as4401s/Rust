use reel::{report, rules::{Pairs, Single}};
use std::io::{ErrorKind, Write};

#[test]
fn same_input_different_rule() {
  let text = b"8\tnot great\r\n9\tgreat great slow";
  let mut out = Vec::new();
  assert_eq!(report(&text[..], &mut out, &Pairs).unwrap(), 2);
  assert_eq!(out, b"8\t-1\tnegative\n9\t1\tpositive\n");
  out.clear();
  report(&text[..], &mut out, &Single).unwrap();
  assert_eq!(out, b"8\t1\tpositive\n9\t1\tpositive\n");
}

#[test]
fn first_bad_row_stops_the_report() {
  let data = "1\tgreat\nbad\tslow\n3\tgreat\n".as_bytes();
  let mut out = Vec::new();
  let err = report(data, &mut out, &Pairs).unwrap_err();
  assert_eq!(err.kind(), ErrorKind::InvalidData);
  assert!(err.to_string().contains("line 2"));
  assert_eq!(out, b"1\t1\tpositive\n");
}

#[test]
fn empty_file_is_a_valid_batch() {
  let mut out = Vec::new();
  assert_eq!(report(&[][..], &mut out, &Pairs).unwrap(), 0);
  assert!(out.is_empty());
}

struct Full;
impl Write for Full {
  fn write(&mut self, _: &[u8]) -> std::io::Result<usize> {
    Err(ErrorKind::WriteZero.into())
  }
  fn flush(&mut self) -> std::io::Result<()> { Ok(()) }
}

#[test]
fn write_failures_reach_the_caller() {
  let data = "1\tgreat\n".as_bytes();
  let error = report(data, Full, &Pairs).unwrap_err();
  assert_eq!(error.kind(), ErrorKind::WriteZero);
}
