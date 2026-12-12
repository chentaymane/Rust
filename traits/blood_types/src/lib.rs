use std::{fmt, str::FromStr};

#[derive(PartialEq, Eq, Hash, Clone, Copy)]
pub enum Antigen {
    A,
    AB,
    B,
    O,
}

#[derive(PartialEq, Eq, Hash, Clone, Copy)]
pub enum RhFactor {
    Positive,
    Negative,
}

#[derive(PartialEq, Eq, Hash, Clone, Copy)]
pub struct BloodType {
    pub antigen: Antigen,
    pub rh_factor: RhFactor,
}

impl FromStr for BloodType {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (name, rh_factor) = if let Some(n) = s.strip_suffix('+') {
            (n, RhFactor::Positive)
        } else if let Some(n) = s.strip_suffix('-') {
            (n, RhFactor::Negative)
        } else {
            return Err(());
        };

        let antigen = match name {
            "A" => Antigen::A,
            "AB" => Antigen::AB,
            "B" => Antigen::B,
            "O" => Antigen::O,
            _ => return Err(()),
        };

        Ok(BloodType { antigen, rh_factor })
    }
}

impl fmt::Debug for BloodType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let antigen = match self.antigen {
            Antigen::A => "A",
            Antigen::AB => "AB",
            Antigen::B => "B",
            Antigen::O => "O",
        };
        let rh = match self.rh_factor {
            RhFactor::Positive => "+",
            RhFactor::Negative => "-",
        };
        write!(f, "{}{}", antigen, rh)
    }
}

impl BloodType {
    pub fn can_receive_from(self, other: Self) -> bool {
        let rh_ok = self.rh_factor == RhFactor::Positive || other.rh_factor == RhFactor::Negative;
        let antigen_ok =
            self.antigen == Antigen::AB || other.antigen == Antigen::O || self.antigen == other.antigen;
        rh_ok && antigen_ok
    }

    pub fn donors(self) -> Vec<Self> {
        Self::all().into_iter().filter(|&other| self.can_receive_from(other)).collect()
    }

    pub fn recipients(self) -> Vec<Self> {
        Self::all().into_iter().filter(|&other| other.can_receive_from(self)).collect()
    }

    fn all() -> Vec<Self> {
        let mut all = vec![];
        for antigen in [Antigen::AB, Antigen::O, Antigen::A, Antigen::B] {
            for rh_factor in [RhFactor::Positive, RhFactor::Negative] {
                all.push(BloodType { antigen, rh_factor });
            }
        }
        all
    }
}