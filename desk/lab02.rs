// Variables and types
// In desk, run cargo run --bin lab02.





fn main() {

  let learning_rate = 0.1;
  // learning_rate = 0.2;

  let mut loss = 10.0;
  loss = loss - 2.5;


  let epochs: u32 = 5;
  let hidden_units: usize = 4;
  let is_training: bool = true;
  let model_name: &str = "tiny";


  let spaces = "   ";
  let spaces = spaces.len();


  let point: (f64, f64) = (1.5, -0.5);
  let weights: [f64; 3] = [0.2, -0.4, 0.7];


  let total_step = epochs as f64 * learning_rate;

  println!("learning_rate = {learning_rate:.2}");
  println!("loss          = {loss:.2}");
  println!("epochs        = {epochs}");
  println!("hidden_units  = {hidden_units}");
  println!("is_training   = {is_training}");
  println!("model_name    = {model_name}");
  println!("spaces        = {spaces}");
  println!("point         = ({:.1}, {:.1})", point.0, point.1);
  println!("weights       = {:?}", weights);
  println!("total_step    = {total_step:.2}");
}
