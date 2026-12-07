use std::ops::{Add, Div, Mul, Sub};

pub trait Scalar:
    Sized
    + Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Div<Output = Self>
{
    type Item;

    fn zero() -> Self::Item;
    fn one() -> Self::Item;
}

impl Scalar for u32 { type Item = u32; fn zero() -> Self::Item { 0 } fn one() -> Self::Item { 1 } }
impl Scalar for u64 { type Item = u64; fn zero() -> Self::Item { 0 } fn one() -> Self::Item { 1 } }
impl Scalar for i32 { type Item = i32; fn zero() -> Self::Item { 0 } fn one() -> Self::Item { 1 } }
impl Scalar for i64 { type Item = i64; fn zero() -> Self::Item { 0 } fn one() -> Self::Item { 1 } }
impl Scalar for f32 { type Item = f32; fn zero() -> Self::Item { 0.0 } fn one() -> Self::Item { 1.0 } }
impl Scalar for f64 { type Item = f64; fn zero() -> Self::Item { 0.0 } fn one() -> Self::Item { 1.0 } }

#[derive(Debug, Eq, PartialEq, Clone)]
pub struct Matrix<T>(pub Vec<Vec<T>>);

impl<T: Clone> Matrix<T> {
    pub fn number_of_cols(&self) -> usize {
        self.0[0].len()
    }

    pub fn number_of_rows(&self) -> usize {
        self.0.len()
    }

    pub fn row(&self, n: usize) -> Vec<T> {
        self.0[n].clone()
    }

    pub fn col(&self, n: usize) -> Vec<T> {
        self.0.iter().map(|r| r[n].clone()).collect()
    }
}

impl<T: Scalar<Item = T> + Clone> Mul for Matrix<T> {
    type Output = Option<Matrix<T>>;

    fn mul(self, rhs: Self) -> Self::Output {
        if self.number_of_cols() != rhs.number_of_rows() {
            return None;
        }
        let mut res = Vec::new();
        for i in 0..self.number_of_rows() {
            let mut line = Vec::new();
            for j in 0..rhs.number_of_cols() {
                let sum = self
                    .row(i)
                    .iter()
                    .zip(rhs.col(j).iter())
                    .fold(T::zero(), |acc, (a, b)| acc + a.clone() * b.clone());
                line.push(sum);
            }
            res.push(line);
        }
        Some(Matrix(res))
    }
}