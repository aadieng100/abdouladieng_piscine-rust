use std::ops::{Add, Sub};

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

impl<T> Add for Matrix<T>
where
    T: Scalar<Item = T> + Add<Output = T> + Clone,
{
    type Output = Option<Matrix<T>>;

    fn add(self, other: Matrix<T>) -> Self::Output {
        if self.0.len() != other.0.len() || self.0[0].len() != other.0[0].len() {
            return None;
        }

        let result = self.0
            .into_iter()
            .zip(other.0.into_iter())
            .map(|(row_self, row_other)| {
                row_self
                    .into_iter()
                    .zip(row_other.into_iter())
                    .map(|(a, b)| a + b)
                    .collect::<Vec<T>>()
            })
            .collect();

        Some(Matrix(result))
    }
}

impl<T> Sub for Matrix<T>
where
    T: Scalar<Item = T> + Sub<Output = T> + Clone,
{
    type Output = Option<Matrix<T>>;

    fn sub(self, other: Matrix<T>) -> Self::Output {
        if self.0.len() != other.0.len() || self.0[0].len() != other.0[0].len() {
            return None;
        }

        let result = self.0
            .into_iter()
            .zip(other.0.into_iter())
            .map(|(row_self, row_other)| {
                row_self
                    .into_iter()
                    .zip(row_other.into_iter())
                    .map(|(a, b)| a - b)
                    .collect::<Vec<T>>()
            })
            .collect();

        Some(Matrix(result))
    }
}
