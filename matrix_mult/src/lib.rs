#[derive(Debug, PartialEq, Eq, Clone)]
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

impl<T: Clone> Matrix<T> {
    pub fn number_of_cols(&self) -> usize {
        if self.0.is_empty() {
            0
        } else {
            self.0[0].len()
        }
    }

    pub fn number_of_rows(&self) -> usize {
        self.0.len()
    }

    pub fn row(&self, n: usize) -> Vec<T> {
        self.0[n].clone()
    }

    pub fn col(&self, n: usize) -> Vec<T> {
        self.0.iter().map(|row| row[n].clone()).collect()
    }
}

use std::ops::Mul;
use std::ops::Add;

impl<T> Mul for Matrix<T>
where
    T: Scalar<Item = T> + Mul<Output = T> + Add<Output = T> + Default + Clone,
{
    type Output = Option<Matrix<T>>;

    fn mul(self, other: Matrix<T>) -> Self::Output {
        let rows_self = self.number_of_rows();
        let cols_self = self.number_of_cols();
        let rows_other = other.number_of_rows();
        let cols_other = other.number_of_cols();

        if cols_self != rows_other {
            return None;
        }

        let mut result = vec![vec![T::default(); cols_other]; rows_self];

        for i in 0..rows_self {
            for j in 0..cols_other {
                for k in 0..cols_self {
                    result[i][j] = result[i][j].clone() + self.0[i][k].clone() * other.0[k][j].clone();
                }
            }
        }

        Some(Matrix(result))
    }
}
