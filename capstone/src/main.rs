use reel::{report, rules::{Pairs, Single, Scorer}};
use std::fs::File;
use std::io::{self, BufReader};
use std::process::ExitCode;

fn run() -> Result<(), String> {
  let usage = "usage: reel <single|pairs> <file>";
  let mut args = std::env::args_os().skip(1);
  let mode = args.next().ok_or(usage)?;
  let path = args.next().ok_or(usage)?;
  if args.next().is_some() { return Err(usage.into()); }
  let rule: &dyn Scorer = match mode.to_str() {
    Some("single") => &Single,
    Some("pairs") => &Pairs,
    _ => return Err(usage.into()),
  };
  let file = File::open(&path)
    .map_err(|e| format!("cannot open {path:?} – {e}"))?;
  let input = BufReader::new(file);
  let n = report(input, io::stdout().lock(), rule).map_err(|e| e.to_string())?;
  eprintln!("{n} reviews");
  Ok(())
}

fn main() -> ExitCode {
  match run() {
    Ok(()) => ExitCode::SUCCESS,
    Err(e) => {
      eprintln!("{e}");
      ExitCode::FAILURE
    }
  }
}
