// Methods
// In desk, run cargo run --bin lab04.






struct Neuron {
  weights: Vec<f64>,
  bias: f64,
}


impl Neuron {

  fn new(weights: Vec<f64>, bias: f64) -> Self {
    Self { weights, bias }
  }



  fn forward(&self, inputs: &[f64]) -> f64 {
    let mut total = self.bias;
    for (weight, input) in self.weights.iter().zip(inputs.iter()) {
      total += weight * input;
    }
    total.max(0.0)
  }


  fn parameter_count(&self) -> usize {
    self.weights.len() + 1
  }
}

fn main() {
  let neuron = Neuron::new(vec![0.5, -0.25], 0.1);

  let first = neuron.forward(&[1.0, 2.0]);
  let second = neuron.forward(&[-1.0, 2.0]);
  println!("input [1.0, 2.0]  -> output {first:.2}");
  println!("input [-1.0, 2.0] -> output {second:.2}");
  println!("parameters: {}", neuron.parameter_count());
}
