pub fn is_pangram(s: &str) -> bool {
    let alphab: Vec<String> = vec![
        "A".to_string(), "B".to_string(), "C".to_string(),
        "D".to_string(), "E".to_string(), "F".to_string(),
        "G".to_string(), "H".to_string(), "I".to_string(),
        "J".to_string(), "K".to_string(), "L".to_string(),
        "M".to_string(), "N".to_string(), "O".to_string(),
        "P".to_string(), "Q".to_string(), "R".to_string(),
        "S".to_string(), "T".to_string(), "U".to_string(),
        "V".to_string(), "W".to_string(), "X".to_string(),
        "Y".to_string(), "Z".to_string(),
    ];

    let s = s.to_uppercase();

    for a in &alphab {
        if !s.contains(a) {
            return false;
        }
    }

    true
}