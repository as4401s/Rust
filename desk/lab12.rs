// Network
// In desk, run cargo run --bin lab12.







trait Layer {
  fn forward(&self, input: &[f64]) -> Vec<f64>;
  fn name(&self) -> String;
  fn parameter_count(&self) -> usize;
}


struct Dense {
  weights: Vec<Vec<f64>>,
  biases: Vec<f64>,
}

struct Relu;
struct Sigmoid;

impl Layer for Dense {
  fn forward(&self, input: &[f64]) -> Vec<f64> {
    self.weights
      .iter()
      .zip(&self.biases)
      .map(|(row, bias)| row.iter().zip(input).map(|(w, x)| w * x).sum::<f64>() + bias)
      .collect()
  }
  fn name(&self) -> String {
    format!("Dense {} -> {}", self.weights[0].len(), self.weights.len())
  }
  fn parameter_count(&self) -> usize {
    self.weights.len() * self.weights[0].len() + self.biases.len()
  }
}

impl Layer for Relu {
  fn forward(&self, input: &[f64]) -> Vec<f64> {
    input.iter().map(|x| x.max(0.0)).collect()
  }
  fn name(&self) -> String {
    "Relu".to_string()
  }
  fn parameter_count(&self) -> usize {
    0
  }
}

impl Layer for Sigmoid {
  fn forward(&self, input: &[f64]) -> Vec<f64> {
    input.iter().map(|x| 1.0 / (1.0 + (-x).exp())).collect()
  }
  fn name(&self) -> String {
    "Sigmoid".to_string()
  }
  fn parameter_count(&self) -> usize {
    0
  }
}

fn main() {
  let network: Vec<Box<dyn Layer>> = vec![
    Box::new(Dense {
      weights: vec![vec![0.5, -0.25], vec![-0.3, 0.8], vec![0.2, 0.2], vec![-0.6, -0.4]],
      biases: vec![0.1, 0.0, -0.1, 0.3],
    }),
    Box::new(Relu),
    Box::new(Dense {
      weights: vec![vec![0.7, -0.5, 0.3, 0.9]],
      biases: vec![0.05],
    }),
    Box::new(Sigmoid),
  ];

  let mut x = vec![1.0, 2.0];
  let mut count = 0;
  println!("Layer        Shape     Parameters    Values");
  println!("Input                                {x:?}");
  for layer in network {
    let inputs = x.len();
    x = layer.forward(&x);
    let params = layer.parameter_count();
    count += params;
    let shape = format!("{inputs} -> {}", x.len());
    println!(
      "{:<12} {:<9} {:>10}    {:.4?}",
      layer.name(), shape, params, x
    );
  }

  println!("{count} parameters");
  assert_eq!(count, 17);
  assert!((x[0] - 0.4061268970658573).abs() < 0.000001);
}
