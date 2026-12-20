use workshop::score;
use std::future::{poll_fn, Future};
use std::sync::Arc;
use std::task::{Context, Poll, Wake, Waker};
use std::thread::{self, Thread};

struct Resume(Thread);

impl Wake for Resume {
  fn wake(self: Arc<Self>) {
    self.0.unpark();
  }
}


async fn arrival() -> &'static str {
  let mut waiting = true;
  poll_fn(|cx| {
    if waiting {
      waiting = false;
      cx.waker().wake_by_ref();
      Poll::Pending
    } else {
      Poll::Ready("great great slow")
    }
  }).await
}

async fn process() -> i32 {
  score(arrival().await)
}

macro_rules! double_score {
  ($review:expr) => {{
    let n = score($review);
    n + n
  }};
}

fn main() {
  let waker = Waker::from(Arc::new(Resume(thread::current())));
  let mut context = Context::from_waker(&waker);
  let mut future = Box::pin(process());
  loop {
    match future.as_mut().poll(&mut context) {
      Poll::Pending => {
      println!("Pending");
      thread::park();
      }
      Poll::Ready(value) => {
      assert_eq!(value, 1);
      println!("Ready({value})");
      break;
      }
    }
  }
  let n = 99;
  assert_eq!(double_score!("great"), 2);
  assert_eq!(n, 99);
  println!("caller n -> {n}");
}
