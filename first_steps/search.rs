use std::io::{self, BufRead, Write};

fn find_lines(mut input: impl BufRead, mut output: impl Write) -> io::Result<()> {
  let mut buffer = String::new();
  loop {
    buffer.clear();
    if input.read_line(&mut buffer)? == 0 {
      return Ok(());
    }
    let line = buffer.trim_end_matches(['\r', '\n']);
    // Move buffer.clear() here to see why the view must finish first.
    if line.split_whitespace().any(|word| word == "late") {
      writeln!(output, "{line}")?;
    }
  }
}

fn main() -> io::Result<()> {
  let messages = b"doors open\nrunning late\nlatest news\n";
  find_lines(&messages[..], io::stdout().lock())
}

#[test]
fn match_words_not_substrings() {
  let mut printed = Vec::new();
  find_lines(&b"late train\r\nlatest\nnever late"[..], &mut printed).unwrap();
  assert_eq!(printed, b"late train\nnever late\n");
}
