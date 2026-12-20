// Ownership
// In desk, run cargo run --bin lab07.








fn consume(label: String) -> usize {
  println!("consume() owns '{label}'");
  label.len()
}


fn length_of(label: &String) -> usize {
  label.len()
}


fn scale_in_place(values: &mut Vec<f64>, factor: f64) {
  for value in values.iter_mut() {
    *value *= factor;
  }
}


fn mean(values: &[f64]) -> f64 {
  values.iter().sum::<f64>() / values.len() as f64
}

fn main() {

  {
    let temporary = String::from("lives inside the braces");
    println!("inside the block: {temporary}");
  }


  let first_owner = String::from("tensor");
  let second_owner = first_owner;
  println!("second_owner = {second_owner}");



  let original = String::from("weights");
  let copy = original.clone();
  println!("original = {original}, copy = {copy}");


  let a = 5;
  let b = a;
  println!("a = {a}, b = {b}");


  let name = String::from("gradient");
  println!("borrowed length = {}", length_of(&name));
  println!("still usable: {name}");
  let consumed_length = consume(name);
  println!("consume() returned {consumed_length}");


  let mut values = vec![1.0, 2.0, 3.0];
  scale_in_place(&mut values, 10.0);
  println!("after scaling: {values:?}, mean = {:.1}", mean(&values));
}
