#[derive(Debug, PartialEq)]
pub struct Matrix<T>(pub Vec<Vec<T>>);

pub trait Scalar {
    type Item;
}

impl Scalar for i32 {
    type Item = i32;
}

impl Scalar for u32 {
    type Item = u32;
}

impl Scalar for f64 {
    type Item = f64;
}

impl<T: Scalar<Item = T> + Clone + Default + From<u8>> Matrix<T> {
    pub fn new() -> Matrix<T> {
        Matrix(vec![vec![T::from(0)]])
    }

    pub fn zero(row: usize, col: usize) -> Matrix<T> {
        Matrix(vec![vec![T::from(0); col]; row])
    }

    pub fn identity(n: usize) -> Matrix<T> {
        let mut mat = vec![vec![T::from(0); n]; n];
        for i in 0..n {
            mat[i][i] = T::from(1);
        }
        Matrix(mat)
    }
}