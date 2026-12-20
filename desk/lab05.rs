// Enums and errors
// In desk, run cargo run --bin lab05.






enum Activation {
  Relu,
  Sigmoid,
  Tanh,
}


fn apply(activation: &Activation, x: f64) -> f64 {
  match activation {
    Activation::Relu => x.max(0.0),
    Activation::Sigmoid => 1.0 / (1.0 + (-x).exp()),
    Activation::Tanh => x.tanh(),
  }
}


fn safe_divide(a: f64, b: f64) -> Option<f64> {
  if b == 0.0 { None } else { Some(a / b) }
}


fn parse_learning_rate(text: &str) -> Result<f64, String> {
  match text.trim().parse::<f64>() {
    Ok(value) if value > 0.0 => Ok(value),
    Ok(_) => Err(format!("'{text}' is not positive")),
    Err(_) => Err(format!("'{text}' is not a number")),
  }
}

fn main() {
  let choices = [
    ("ReLU", Activation::Relu),
    ("Sigmoid", Activation::Sigmoid),
    ("Tanh", Activation::Tanh),
  ];
  for (name, activation) in &choices {
    println!("{name:8} of -1.0 = {:.3}", apply(activation, -1.0));
  }


  match safe_divide(10.0, 4.0) {
    Some(value) => println!("10 / 4 = {value}"),
    None => println!("cannot divide by zero"),
  }
  match safe_divide(1.0, 0.0) {
    Some(value) => println!("1 / 0 = {value}"),
    None => println!("1 / 0 gives None"),
  }


  for text in ["0.01", "fast"] {
    match parse_learning_rate(text) {
      Ok(value) => println!("learning rate {value} accepted"),
      Err(message) => println!("{message}"),
    }
  }
}
