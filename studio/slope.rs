fn loss(w: f64, b: f64) -> f64 {
  let data = [(1., 3.), (2., 5.), (3., 7.)];
  data.iter()
    .map(|(x, t)| (w * x + b - t).powi(2))
    .sum::<f64>() / data.len() as f64
}

fn main() {
  let h = 0.00001;
  let dw = (loss(h, 0.) - loss(-h, 0.)) / (2. * h);
  let db = (loss(0., h) - loss(0., -h)) / (2. * h);
  assert!((dw + 68. / 3.).abs() < 1e-6);
  assert!((db + 10.).abs() < 1e-6);
  let step = |rate: f64| loss(-rate * dw, -rate * db);
  println!("start {:.3}, small {:.3}, large {:.3}",
      loss(0., 0.), step(0.01), step(1.0));
  assert!(step(0.01) < loss(0., 0.));
  assert!(step(1.) > loss(0., 0.));
}
