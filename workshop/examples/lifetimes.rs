use std::cell::RefCell;
use std::rc::Rc;

struct Ticket(&'static str);

impl Drop for Ticket {
  fn drop(&mut self) {
    println!("returned {}", self.0);
  }
}

fn longer<'a>(a: &'a str, b: &'a str) -> &'a str {
  if a.len() >= b.len() { a } else { b }
}

fn main() {
  let outer = String::from("Orbit");
  {
    let inner = String::from("Wave");
    let result = longer(&outer, &inner);
    println!("{result}");
    assert_eq!(result, "Orbit");
  }

  {
    let ticket = Box::new(Ticket("Orbit"));
    println!("held {}", ticket.0);
  }

  let first = Rc::new(outer);
  let weak = Rc::downgrade(&first);
  assert_eq!(Rc::strong_count(&first), 1);
  let second = Rc::clone(&first);
  assert_eq!(Rc::strong_count(&first), 2);
  drop(first);
  assert_eq!(Rc::strong_count(&second), 1);
  drop(second);
  assert!(weak.upgrade().is_none());

  let total = RefCell::new(0);
  let mut writer = total.borrow_mut();
  *writer += 1;
  assert!(total.try_borrow().is_err());
  drop(writer);
  assert_eq!(*total.borrow(), 1);
}
