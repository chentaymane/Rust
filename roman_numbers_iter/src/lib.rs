#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RomanDigit {
    I, V, X, L, C, D, M,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RomanNumber(pub Vec<RomanDigit>);

impl From<u32> for RomanNumber {
    fn from(mut n: u32) -> Self {
        use RomanDigit::*;

        let mut res = Vec::new();

        for (v, digits) in [
            (1000, vec![M]),
            (900, vec![C, M]),
            (500, vec![D]),
            (400, vec![C, D]),
            (100, vec![C]),
            (90, vec![X, C]),
            (50, vec![L]),
            (40, vec![X, L]),
            (10, vec![X]),
            (9, vec![I, X]),
            (5, vec![V]),
            (4, vec![I, V]),
            (1, vec![I]),
        ] {
            while n >= v {
                res.extend(digits.clone());
                n -= v;
            }
        }

        Self(res)
    }
}

impl From<RomanNumber> for u32 {
    fn from(n: RomanNumber) -> Self {
        let mut res = 0;
        let mut prev = 0;

        for d in n.0.iter().rev() {
            let v = match d {
                RomanDigit::I => 1,
                RomanDigit::V => 5,
                RomanDigit::X => 10,
                RomanDigit::L => 50,
                RomanDigit::C => 100,
                RomanDigit::D => 500,
                RomanDigit::M => 1000,
            };

            if v < prev {
                res -= v;
            } else {
                res += v;
            }

            prev = v;
        }

        res
    }
}

impl Iterator for RomanNumber {
    type Item = Self;

    fn next(&mut self) -> Option<Self> {
        let n = u32::from(self.clone());
        *self = Self::from(n + 1);
        Some(self.clone())
    }
}