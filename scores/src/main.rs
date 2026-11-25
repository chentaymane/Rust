use std::collections::HashMap;

pub fn score(s: &str) -> u64 {
    let mut m: HashMap<u64, Vec<String>> = HashMap::new();

    m.insert(1 as u64, vec!["A".to_string(), "E".to_string(), "I".to_string(), "O".to_string(), "U".to_string(), "L".to_string(), "N".to_string(), "R".to_string(), "S".to_string(), "T".to_string()]);

    m.insert(2 as u64, vec!["D".to_string(), "G".to_string()]);

    m.insert(3 as u64, vec!["B".to_string(), "C".to_string(), "M".to_string(), "P".to_string()]);

    m.insert(4 as u64, vec!["F".to_string(), "H".to_string(), "V".to_string(), "W".to_string(), "Y".to_string()]);

    m.insert(5 as u64, vec!["K".to_string()]);

    m.insert(8 as u64, vec!["J".to_string(), "X".to_string()]);

    m.insert(10 as u64, vec!["Q".to_string(), "Z".to_string()]);

    let mut total = 0;

    for c in s.to_uppercase().chars() {
        for (value, letters) in &m {
            if letters.contains(&c.to_string()) {
                total += value;
                break;
            }
        }
    }

    total
}