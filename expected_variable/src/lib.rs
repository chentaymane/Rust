
pub fn edit_distance(source: &str, target: &str) -> usize {
    let left: Vec<char> = source.chars().collect();
    let right: Vec<char> = target.chars().collect();

    let mut table = vec![vec![0; right.len() + 1]; left.len() + 1];

    for row in 0..=left.len() {
        table[row][0] = row;
    }

    for col in 0..=right.len() {
        table[0][col] = col;
    }

    for (i, a) in left.iter().enumerate() {
        for (j, b) in right.iter().enumerate() {
            if a == b {
                table[i + 1][j + 1] = table[i][j];
            } else {
                table[i + 1][j + 1] = aprox(&table, i + 1, j + 1) + 1;
            }
        }
    }

    table[left.len()][right.len()]
}

fn aprox(table: &Vec<Vec<usize>>, row: usize, col: usize) -> usize {
    let above = table[row - 1][col];
    let diagonal = table[row - 1][col - 1];
    let before = table[row][col - 1];

    above.min(diagonal).min(before)
}

fn is_camel_or_snake(name: &str) -> bool {
    if name.is_empty() {
        return false;
    }

    if !name.chars().all(|ch| ch.is_ascii_alphanumeric() || ch == '_') {
        return false;
    }

    if name.contains('_') {
        return !name.starts_with('_')
            && !name.ends_with('_')
            && !name.contains("__");
    }

    let first_is_letter = name
        .chars()
        .next()
        .is_some_and(|ch| ch.is_ascii_alphabetic());

    let upper_exists = name.chars().any(|ch| ch.is_ascii_uppercase());
    let lower_exists = name.chars().any(|ch| ch.is_ascii_lowercase());

    first_is_letter && upper_exists && lower_exists
}

pub fn expected_variable(compared: &str, expected: &str) -> Option<String> {
    if expected.is_empty() || !is_camel_or_snake(compared) {
        return None;
    }

    let actual = compared.to_lowercase();
    let wanted = expected.to_lowercase();

    let length = wanted.chars().count();
    let difference = edit_distance(&actual, &wanted);

    let percentage =
        (length as f64 - difference as f64) / length as f64 * 100.0;

    if percentage <= 50.0 {
        None
    } else {
        Some(format!("{}%", percentage.round() as usize))
    }
}
