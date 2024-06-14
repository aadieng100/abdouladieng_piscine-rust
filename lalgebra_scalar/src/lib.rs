pub trait Scalar: Copy + PartialEq {
    fn zero() -> Self;
    fn one() -> Self;

    // fn add(self, rhs: Self) -> Self where Self: Sized;
    // fn sub(self, rhs: Self) -> Self where Self: Sized;
    // fn mul(self, rhs: Self) -> Self where Self: Sized;
    // fn div(self, rhs: Self) -> Self where Self: Sized;
}

impl Scalar for u32 {
    fn zero() -> Self { 0 }
    fn one() -> Self { 1 }

    // fn add(self, rhs: Self) -> Self { self + rhs }
    // fn sub(self, rhs: Self) -> Self { self - rhs }
    // fn mul(self, rhs: Self) -> Self { self * rhs }
    // fn div(self, rhs: Self) -> Self { self / rhs }
}

impl Scalar for u64 {
    fn zero() -> Self { 0 }
    fn one() -> Self { 1 }

    // fn add(self, rhs: Self) -> Self { self + rhs }
    // fn sub(self, rhs: Self) -> Self { self - rhs }
    // fn mul(self, rhs: Self) -> Self { self * rhs }
    // fn div(self, rhs: Self) -> Self { self / rhs }
}

impl Scalar for i32 {
    fn zero() -> Self { 0 }
    fn one() -> Self { 1 }

    // fn add(self, rhs: Self) -> Self { self + rhs }
    // fn sub(self, rhs: Self) -> Self { self - rhs }
    // fn mul(self, rhs: Self) -> Self { self * rhs }
    // fn div(self, rhs: Self) -> Self { self / rhs }
}

impl Scalar for i64 {
    fn zero() -> Self { 0 }
    fn one() -> Self { 1 }

    // fn add(self, rhs: Self) -> Self { self + rhs }
    // fn sub(self, rhs: Self) -> Self { self - rhs }
    // fn mul(self, rhs: Self) -> Self { self * rhs }
    // fn div(self, rhs: Self) -> Self { self / rhs }
}

impl Scalar for f32 {
    fn zero() -> Self { 0.0 }
    fn one() -> Self { 1.0 }

    // fn add(self, rhs: Self) -> Self { self + rhs }
    // fn sub(self, rhs: Self) -> Self { self - rhs }
    // fn mul(self, rhs: Self) -> Self { self * rhs }
    // fn div(self, rhs: Self) -> Self { self / rhs }
}

impl Scalar for f64 {
    fn zero() -> Self { 0.0 }
    fn one() -> Self { 1.0 }

    // fn add(self, rhs: Self) -> Self { self + rhs }
    // fn sub(self, rhs: Self) -> Self { self - rhs }
    // fn mul(self, rhs: Self) -> Self { self * rhs }
    // fn div(self, rhs: Self) -> Self { self / rhs }
}