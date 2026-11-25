pub mod boss;
pub mod member;

pub use boss::Boss;
pub use member::{Member, Role};

use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, PartialEq)]
pub struct Mob {
    pub name: String,
    pub boss: Boss,
    pub members: HashMap<String, Member>,
    pub cities: HashSet<String>,
    pub wealth: u64,
}

impl Mob {
    pub fn recruit(&mut self, info: (&str, u32)) {
        self.members.insert(
            info.0.to_string(),
            Member {
                role: Role::Associate,
                age: info.1,
            },
        );
    }

    pub fn steal(&mut self, target: &mut Mob, amount: u64) {
        let money = amount.min(target.wealth);

        target.wealth -= money;
        self.wealth += money;
    }

    pub fn conquer_city(&mut self, others: &[&Mob], city: String) {
        for mob in others {
            if mob.cities.contains(&city) {
                return;
            }
        }

        self.cities.insert(city);
    }

    pub fn attack(&mut self, other: &mut Mob) {
        let mut my_power = 0;
        let mut other_power = 0;

        for member in self.members.values() {
            my_power += match member.role {
                Role::Underboss => 4,
                Role::Caporegime => 3,
                Role::Soldier => 2,
                Role::Associate => 1,
            };
        }

        for member in other.members.values() {
            other_power += match member.role {
                Role::Underboss => 4,
                Role::Caporegime => 3,
                Role::Soldier => 2,
                Role::Associate => 1,
            };
        }

        let (winner, loser) = if my_power > other_power {
            (self, other)
        } else {
            (other, self)
        };

        if let Some(age) = loser.members.values().map(|m| m.age).min() {
            loser.members.retain(|_, member| member.age != age);
        }

        if loser.members.is_empty() {
            winner.wealth += loser.wealth;
            loser.wealth = 0;

            for city in loser.cities.drain() {
                winner.cities.insert(city);
            }
        }
    }
}