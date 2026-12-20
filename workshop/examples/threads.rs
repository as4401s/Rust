use workshop::score;
use std::sync::{Arc, Mutex, mpsc};
use std::thread;

fn sum(reviews: &[&str]) -> i32 {
  reviews.iter().map(|text| score(text)).sum()
}

fn main() {
  let (send, receive) = mpsc::channel::<String>();
  let (reply, result) = mpsc::channel();
  let worker = thread::spawn(move || {
    let text = receive.recv().expect("waiting for review");
    reply.send(score(&text)).expect("returning score");
  });
  let review = String::from("great great slow");
  send.send(review).expect("sending review");
  let points = result.recv().expect("waiting for score");
  worker.join().expect("joining scorer");
  assert_eq!(points, 1);
  println!("channel -> {points}");

  let total = Arc::new(Mutex::new(0));
  let jobs: Vec<_> = [1, -1].into_iter().map(|points| {
    let total = Arc::clone(&total);
    thread::spawn(move || {
      let mut guard = total.lock().expect("unpoisoned mutex");
      *guard += points;
    })
  }).collect();
  for job in jobs {
    job.join().expect("joining writer");
  }
  let locked_total = *total.lock().expect("unpoisoned mutex");
  assert_eq!(locked_total, 0);
  println!("shared counter -> {locked_total}");

  let batch = ["great", "great", "slow", "great but slow"];
  let points = thread::scope(|s| {
    let a = s.spawn(|| sum(&batch[..2]));
    let b = s.spawn(|| sum(&batch[2..]));
    a.join().unwrap() + b.join().unwrap()
  });
  assert_eq!(points, 1);
  println!("scoped total -> {points}");
}
