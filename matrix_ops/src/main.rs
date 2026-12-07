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

#[derive(Debug, Eq, PartialEq, Clone, Copy)]
pub struct Matrix<const W: usize, const H: usize, T>(pub [[T; W]; H]);

impl<const W: usize, const H: usize, T: Scalar<Item = T> + Copy> Matrix<W, H, T> {
    pub fn zero() -> Self {
        Self([[T::zero(); W]; H])
    }
}

impl<const S: usize, T: Scalar<Item = T> + Copy> Matrix<S, S, T> {
    pub fn identity() -> Self {
        let mut res = Self::zero();
        for i in 0..S {
            for j in 0..S {
                if i == j {
                    res.0[i][j] = T::one();
                }
            }
        }
        res
    }
}

#[derive(Debug, Eq, PartialEq, Clone, Copy)]
pub struct Wrapper<const W: usize, const H: usize, T>(pub Matrix<W, H, T>);

impl<const W: usize, const H: usize, T> From<[[T; W]; H]> for Wrapper<W, H, T> {
    fn from(arr: [[T; W]; H]) -> Self {
        Wrapper(Matrix(arr))
    }
}

impl<const W: usize, const H: usize, T: Scalar<Item = T> + Copy> Add for Wrapper<W, H, T> {
    type Output = Self;

    fn add(self, rhs: Self) -> Self {
        let mut res = self;
        for i in 0..H {
            for j in 0..W {
                res.0 .0[i][j] = self.0 .0[i][j] + rhs.0 .0[i][j];
            }
        }
        res
    }
}

impl<const W: usize, const H: usize, T: Scalar<Item = T> + Copy> Sub for Wrapper<W, H, T> {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self {
        let mut res = self;
        for i in 0..H {
            for j in 0..W {
                res.0 .0[i][j] = self.0 .0[i][j] - rhs.0 .0[i][j];
            }
        }
        res
    }
}

impl<const S: usize, T: Scalar<Item = T> + Copy> Mul for Wrapper<S, S, T> {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self {
        let mut res = Matrix::<S, S, T>::zero();
        for i in 0..S {
            for j in 0..S {
                for k in 0..S {
                    res.0[i][j] = res.0[i][j] + self.0 .0[i][k] * rhs.0 .0[k][j];
                }
            }
        }
        Wrapper(res)
    }
}