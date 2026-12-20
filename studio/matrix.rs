fn multiply(a: [[i32; 3]; 2], b: [[i32; 2]; 3]) -> [[i32; 2]; 2] {
  let mut result = [[0; 2]; 2];
  for row in 0..2 {
    for col in 0..2 {
      for k in 0..3 {
        result[row][col] += a[row][k] * b[k][col];
      }
    }
  }
  result
}

fn main() {
  let rows = [[1, 2, 3], [4, 5, 6]];
  let columns = [[1, 0], [0, 1], [1, 1]];
  let product = multiply(rows, columns);
  println!("{product:?}");
  assert_eq!(product, [[4, 5], [10, 11]]);
  let swapped = [[5, 4], [11, 10]];
  assert_eq!(product.iter().flatten().sum::<i32>(), swapped.iter().flatten().sum::<i32>());
  assert_ne!(product, swapped);
}
