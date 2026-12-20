use std::sync::mpsc::sync_channel;
use std::thread;

fn main() {
  let (send, receive) = sync_channel(1);
  let more = send.clone();
  let a = thread::spawn(move || {
    for n in [1, 3, 5] { send.send(n).unwrap(); }
  });
  let b = thread::spawn(move || {
    for n in [2, 4, 6] { more.send(n).unwrap(); }
  });
  let mut collected: Vec<_> = receive.into_iter().collect();
  a.join().unwrap();
  b.join().unwrap();
  collected.sort();
  assert_eq!(collected, [1, 2, 3, 4, 5, 6]);
  println!("{collected:?}");
}
