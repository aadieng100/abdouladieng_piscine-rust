#[derive(Debug, PartialEq, Eq)]
pub struct Matrix(pub(i32, i32), pub(i32, i32));

pub fn transpose(m: Matrix) -> Matrix {
    let Matrix(first_pair, second_pair) = m;
    let (a, b) = first_pair;
    let (c, d) = second_pair;
    return Matrix((a, c), (b, d))
}
