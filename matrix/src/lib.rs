use std::ops::{Add, Div, Mul, Sub};

pub trait Scalar:
    Sized + Add<Output = Self> + Sub<Output = Self> + Mul<Output = Self> + Div<Output = Self>
{
    type Item;
    fn zero() -> Self::Item;
    fn one() -> Self::Item;
}

macro_rules! impl_scalar {
    ($($t:ty => $z:expr, $o:expr);* $(;)?) => {
        $(impl Scalar for $t {
            type Item = $t;
            fn zero() -> Self::Item { $z }
            fn one() -> Self::Item { $o }
        })*
    };
}

impl_scalar! {
    u32 => 0, 1;
    u64 => 0, 1;
    i32 => 0, 1;
    i64 => 0, 1;
    f32 => 0.0, 1.0;
    f64 => 0.0, 1.0;
}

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
            res.0[i][i] = T::one();
        }
        res
    }
}
