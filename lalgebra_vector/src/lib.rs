use std::fmt::Debug;
use std::ops::Add;

// Définition du trait Scalar pour limiter les types utilisables dans Vector
pub trait Scalar:
    Add<Output = Self> + Clone + Debug + PartialEq + std::ops::Mul<Output = Self>
{
}

impl Scalar for i64 {}
impl Scalar for f64 {}
impl Scalar for i32 {}

// Définition de la structure Vector
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Vector<T: Scalar>(pub Vec<T>);

impl<T: Scalar> Add for Vector<T> {
    type Output = Option<Vector<T>>;

    fn add(self, other: Vector<T>) -> Option<Vector<T>> {
        if self.0.len() != other.0.len() {
            return None;
        }
        let result: Vec<T> = self
            .0
            .iter()
            .zip(other.0.iter())
            .map(|(a, b)| a.clone() + b.clone())
            .collect();
        Some(Vector(result))
    }
}

impl<T: Scalar> Vector<T> {
    pub fn new() -> Self {
        Vector(Vec::new())
    }

    pub fn dot(&self, other: &Self) -> Option<T> {
        if self.0.len() != other.0.len() {
            return None;
        }
        let result = self
            .0
            .iter()
            .zip(other.0.iter())
            .map(|(a, b)| a.clone() * b.clone())
            .fold(None, |acc, x| match acc {
                Some(sum) => Some(sum + x),
                None => Some(x),
            });
        result
    }
}
