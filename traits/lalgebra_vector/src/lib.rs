use std::ops::{Add, Sub, Mul, Div};

pub trait Scalar:
    Sized
    + Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Div<Output = Self>
{
    fn zero() -> Self;
}

impl<T> Scalar for T
where
    T: Sized
        + Add<Output = T>
        + Sub<Output = T>
        + Mul<Output = T>
        + Div<Output = T>
        + Default,
{
    fn zero() -> Self {
        Self::default()
    }
}

#[derive(Debug, PartialEq)]
pub struct Vector<T: Scalar>(pub Vec<T>);

impl<T: Scalar> Add for Vector<T> {
    type Output = Option<Self>;

    fn add(self, rhs: Self) -> Self::Output {
        if self.0.len() != rhs.0.len() {
            return None;
        }

        let mut res = Vec::new();

        for (a, b) in self.0.into_iter().zip(rhs.0) {
            res.push(a + b);
        }

        Some(Vector(res))
    }
}

impl<T: Scalar> Vector<T> {
    pub fn dot(self, rhs: Self) -> Option<T> {
        if self.0.len() != rhs.0.len() {
            return None;
        }

        let mut res = T::zero();

        for (a, b) in self.0.into_iter().zip(rhs.0) {
            res = res + a * b;
        }

        Some(res)
    }
}