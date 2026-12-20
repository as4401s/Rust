// Matrices
// In desk, run cargo run --bin lab10.







use std::time::Instant;


fn dot(a: &[f32], b: &[f32]) -> f32 {
  let mut total = 0.0;
  for i in 0..a.len() {
    total += a[i] * b[i];
  }
  total
}


fn make_matrix(n: usize, seed: usize) -> Vec<f32> {
  (0..n * n).map(|i| ((i * seed) % 7) as f32 * 0.5).collect()
}


fn matmul(a: &[f32], b: &[f32], n: usize) -> Vec<f32> {
  let mut result = vec![0.0f32; n * n];
  for row in 0..n {
    for col in 0..n {
      let mut total = 0.0;
      for k in 0..n {
        total += a[row * n + k] * b[k * n + col];
      }
      result[row * n + col] = total;
    }
  }
  result
}

fn main() {
  println!("dot([1, 2, 3], [4, 5, 6]) = {}", dot(&[1.0, 2.0, 3.0], &[4.0, 5.0, 6.0]));

  let n = 256;
  let a = make_matrix(n, 3);
  let b = make_matrix(n, 5);

  let start = Instant::now();
  let c = matmul(&a, &b, n);
  let elapsed_ms = start.elapsed().as_secs_f64() * 1000.0;


  let checksum: f64 = c.iter().map(|&value| value as f64).sum();
  println!("matrix size: {n} x {n}");
  println!("checksum: {checksum}");
  println!("time: {elapsed_ms:.1} ms");
}
