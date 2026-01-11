use distances::vectors::euclidean;

fn main() {
    let a = vec![1.0, 2.0, 3.0];
    let b = vec![4.0, 5.0, 6.0];

    let distance: f64 = euclidean(&a, &b);

    println!("Distance: {}", distance);
}
