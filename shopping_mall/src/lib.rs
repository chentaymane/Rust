
use std::collections::HashMap;

#[inline]
fn coerce_map<V>(map: HashMap<impl Into<String>, V>) -> HashMap<String, V> {
    map.into_iter().map(|(key, value)| (key.into(), value)).collect()
}

#[derive(Debug, Clone, PartialEq)]
pub struct Mall {
    pub name: String,
    pub guards: HashMap<String, Guard>,
    pub floors: HashMap<String, Floor>,
}

impl Mall {
    pub fn new(
        name: impl Into<String>,
        guards: HashMap<impl Into<String>, Guard>,
        floors: HashMap<impl Into<String>, Floor>,
    ) -> Self {
        Self {
            name: name.into(),
            guards: coerce_map(guards),
            floors: coerce_map(floors),
        }
    }

    pub fn change_name(&mut self, new_name: impl Into<String>) {
        self.name = new_name.into();
    }

    pub fn hire_guard(&mut self, name: impl Into<String>, guard: Guard) {
        self.guards.insert(name.into(), guard);
    }

    pub fn fire_guard(&mut self, name: impl Into<String>) {
        self.guards.remove(&name.into());
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Guard {
    pub age: u32,
    pub years_experience: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Floor {
    pub stores: HashMap<String, Store>,
    pub size_limit: u64,
}

impl Floor {
    pub fn new(stores: HashMap<impl Into<String>, Store>, size_limit: u64) -> Self {
        Self {
            stores: coerce_map(stores),
            size_limit,
        }
    }

    pub fn replace_store(&mut self, name: impl Into<String>, with: Store) {
        self.stores.entry(name.into()).and_modify(|store| *store = with);
    }

    pub fn add_store(&mut self, name: impl Into<String>, store: Store) -> Result<(), ()> {
        let used: u64 = self.stores.values().map(|s| s.square_meters).sum();

        if used + store.square_meters <= self.size_limit {
            self.stores.insert(name.into(), store);
            Ok(())
        } else {
            Err(())
        }
    }

    pub fn remove_store(&mut self, name: impl Into<String>) {
        self.stores.remove(&name.into());
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Store {
    pub employees: HashMap<String, Employee>,
    pub square_meters: u64,
}

impl Store {
    pub fn new(employees: HashMap<impl Into<String>, Employee>, square_meters: u64) -> Self {
        Self {
            employees: coerce_map(employees),
            square_meters,
        }
    }

    pub fn hire_employee(&mut self, name: impl Into<String>, employee: Employee) {
        self.employees.insert(name.into(), employee);
    }

    pub fn fire_employee(&mut self, name: impl Into<String>) {
        self.employees.remove(&name.into());
    }

    pub fn expand(&mut self, by: u64) {
        self.square_meters += by;
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Employee {
    pub age: u32,
    // Start and end of the employee's shift
    pub working_hours: (u32, u32),
    pub salary: f64,
}

impl Employee {
    pub fn birthday(&mut self) {
        self.age += 1;
    }

    pub fn change_workload(&mut self, from: u32, to: u32) {
        self.working_hours = (from, to);
    }

    pub fn raise(&mut self, amount: f64) {
        self.salary += amount;
    }

    pub fn cut(&mut self, amount: f64) {
        self.salary -= amount;
    }
}

pub fn biggest_store(mall: &Mall) -> (&String, &Store) {
    mall.floors
        .values()
        .flat_map(|level| level.stores.iter())
        .max_by_key(|(_, shop)| shop.square_meters)
        .expect("No store found in the mall")
}

pub fn highest_paid_employee(mall: &Mall) -> Vec<(&String, &Employee)> {
    let mut best_salary = f64::NEG_INFINITY;
    let mut result = Vec::new();

    for level in mall.floors.values() {
        for shop in level.stores.values() {
            for (name, worker) in &shop.employees {
                if worker.salary > best_salary {
                    best_salary = worker.salary;
                    result.clear();
                    result.push((name, worker));
                } else if (worker.salary - best_salary).abs() < f64::EPSILON {
                    result.push((name, worker));
                }
            }
        }
    }

    result
}

pub fn nbr_of_employees(mall: &Mall) -> usize {
    let count: usize = mall.floors
        .values()
        .flat_map(|level| level.stores.values())
        .map(|shop| shop.employees.len())
        .sum();

    count + mall.guards.len()
}

pub fn check_for_securities(mall: &mut Mall, mut guards: HashMap<String, Guard>) {
    let area: u64 = mall.floors.values().map(|level| level.size_limit).sum();
    let needed = (area / 200) as usize;

    while mall.guards.len() < needed {
        if let Some((guard_name, person)) = guards.iter().next() {
            let name = guard_name.clone();
            let guard = *person;

            guards.remove(&name);
            mall.hire_guard(name, guard);
        } else {
            break;
        }
    }
}

pub fn cut_or_raise(mall: &mut Mall) {
    for level in mall.floors.values_mut() {
        for shop in level.stores.values_mut() {
            for worker in shop.employees.values_mut() {
                let time_worked = worker.working_hours.1
                    .saturating_sub(worker.working_hours.0);

                let change = worker.salary / 10.0;

                if time_worked >= 10 {
                    worker.raise(change);
                } else {
                    worker.cut(change);
                }
            }
        }
    }
}
