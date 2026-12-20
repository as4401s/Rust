// Control flow
// In desk, run cargo run --bin lab03.





fn main() {

  let mut sum_of_squares = 0;
  for n in 1..=5 {
    sum_of_squares += n * n;
  }
  println!("sum of squares from 1 to 5 = {sum_of_squares}");


  let batch_size = 32;
  let size_label = if batch_size >= 64 { "large" } else { "small" };
  println!("batch size {batch_size} is {size_label}");


  let mut loss = 8.0_f64;
  let mut epoch = 0;
  while loss > 1.0 {
    loss = loss / 2.0;
    epoch += 1;
    println!("epoch {epoch}: loss = {loss:.3}");
  }


  let mut tries = 0;
  let answer = loop {
    tries += 1;
    if tries * tries > 50 {
      break tries;
    }
  };
  println!("first square above 50 comes from {answer}");
}
