// Traits
// In desk, run cargo run --bin lab08.








trait Layer {

  fn forward(&self, input: &[f64]) -> Vec<f64>;

  fn name(&self) -> String;
}


struct Affine {
  scale: f64,
  offset: f64,
}


struct Relu;

impl Layer for Affine {
  fn forward(&self, input: &[f64]) -> Vec<f64> {
    input.iter().map(|x| x * self.scale + self.offset).collect()
  }
  fn name(&self) -> String {
    format!("Affine(scale={}, offset={})", self.scale, self.offset)
  }
}

impl Layer for Relu {
  fn forward(&self, input: &[f64]) -> Vec<f64> {
    input.iter().map(|x| x.max(0.0)).collect()
  }
  fn name(&self) -> String {
    "Relu".to_string()
  }
}


fn largest<T: PartialOrd + Copy>(items: &[T]) -> T {
  let mut best = items[0];
  for &item in items {
    if item > best {
      best = item;
    }
  }
  best
}

fn main() {

  let pipeline: Vec<Box<dyn Layer>> = vec![
    Box::new(Affine { scale: 2.0, offset: -1.0 }),
    Box::new(Relu),
  ];

  let mut values = vec![-1.0, 0.5, 2.0];
  println!("input: {values:?}");
  for layer in &pipeline {
    values = layer.forward(&values);
    println!("after {:30} -> {values:?}", layer.name());
  }


  println!("largest integer: {}", largest(&[3, 9, 4]));
  println!("largest decimal: {}", largest(&[0.2, 0.9, 0.4]));
}
