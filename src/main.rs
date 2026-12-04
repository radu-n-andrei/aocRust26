use std::fmt;

#[derive(Debug)]
struct Matrix(f32, f32, f32, f32);

impl fmt::Display for Matrix {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({}, {})\n({}, {})", self.0, self.1, self.2, self.3)
    }
}

fn transpose(matrix: &Matrix) -> Matrix {
    let (a, b, c, d) = (matrix.0, matrix.1, matrix.2, matrix.3);
    Matrix(a, c, b, d)
}

fn main() {
    println!("Hello, world!");
    let mat = Matrix(1.0, 2.0, 3.0, 4.0);
    println!("{}\n", mat);
    println!("Transposed:\n{}", transpose(&mat));
    println!("{}\n", mat);
}
