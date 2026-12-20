// Collections
// In desk, run cargo run --bin lab06.





use std::collections::HashMap;

fn main() {

  let scores: Vec<f64> = vec![72.0, 85.0, 90.0, 66.0, 78.0, 91.0];


  let total: f64 = scores.iter().sum();
  let mean = total / scores.len() as f64;


  let variance: f64 = scores.iter().map(|s| (s - mean).powi(2)).sum::<f64>() / scores.len() as f64;
  let std_dev = variance.sqrt();
  println!("mean = {mean:.2}, standard deviation = {std_dev:.2}");


  let above_mean: Vec<f64> = scores.iter().copied().filter(|s| *s > mean).collect();
  println!("scores above the mean: {above_mean:?}");


  let text = "the cat sat on the mat the end";
  let mut counts: HashMap<&str, i32> = HashMap::new();
  for word in text.split_whitespace() {
    *counts.entry(word).or_insert(0) += 1;
  }


  let mut pairs: Vec<(&str, i32)> = counts.into_iter().collect();
  pairs.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
  for (word, count) in pairs.iter().take(3) {
    println!("{word}: {count}");
  }
}
