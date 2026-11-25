mod mobs;

pub use crate::mobs::{Boss, Member, Mob, Role, boss, member};

#[cfg(test)]
mod tests {
    use crate::mobs::{Mob, boss::Boss, member::Role};

    fn mob(name: &str, wealth: u64) -> Mob {
        Mob {
            name: name.to_string(),
            boss: Boss::new(name, 50),
            members: Default::default(),
            cities: Default::default(),
            wealth,
        }
    }

    #[test]
    fn stronger_mob_removes_all_members_tied_for_youngest() {
        let mut attacker = mob("Attacker", 10);
        let mut defender = mob("Defender", 20);
        attacker.recruit(("A", 35));
        let member = attacker.members.get_mut("A").unwrap();
        assert_eq!(member.role, Role::Associate);
        for role in [Role::Soldier, Role::Caporegime, Role::Underboss] {
            member.get_promotion();
            assert_eq!(member.role, role);
        }

        defender.recruit(("B", 20));
        defender.recruit(("C", 20));
        defender.recruit(("D", 25));
        defender.conquer_city(&[], "Rome".to_string());

        attacker.attack(&mut defender);
        assert_eq!(defender.members.len(), 1);
        assert!(defender.members.contains_key("D"));
        assert_eq!(defender.wealth, 20);
        assert!(defender.cities.contains("Rome"));

        attacker.attack(&mut defender);
        assert!(defender.members.is_empty());
        assert!(defender.cities.is_empty());
        assert_eq!(defender.wealth, 0);
        assert!(attacker.cities.contains("Rome"));
        assert_eq!(attacker.wealth, 30);
    }

    #[test]
    fn attacker_loses_a_tie() {
        let mut attacker = mob("Attacker", 10);
        let mut defender = mob("Defender", 20);
        attacker.recruit(("A", 30));
        defender.recruit(("B", 20));

        attacker.attack(&mut defender);
        assert!(attacker.members.is_empty());
        assert!(defender.members.contains_key("B"));
        assert_eq!(defender.wealth, 30);
    }

    #[test]
    fn stealing_is_capped_and_occupied_cities_cannot_be_claimed() {
        let mut first = mob("First", 10);
        let mut second = mob("Second", 20);
        first.steal(&mut second, 5);
        assert_eq!((first.wealth, second.wealth), (15, 15));
        first.steal(&mut second, 50);
        assert_eq!((first.wealth, second.wealth), (30, 0));

        second.conquer_city(&[], "Rome".to_string());
        first.conquer_city(&[&second], "Rome".to_string());
        assert!(first.cities.is_empty());
        first.conquer_city(&[&second], "Paris".to_string());
        assert!(first.cities.contains("Paris"));
    }

    #[test]
    #[should_panic(expected = "Already an Underboss")]
    fn underboss_cannot_be_promoted() {
        let mut crew = mob("Crew", 0);
        crew.recruit(("A", 30));
        let member = crew.members.get_mut("A").unwrap();
        member.role = Role::Underboss;
        member.get_promotion();
    }
}
