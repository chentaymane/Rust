pub fn edit_distance(source: &str, target: &str) -> usize {
    let a: Vec<char> = source.chars().collect();
    let b: Vec<char> = target.chars().collect();

    from_a_to_b(&a, &b)
}

pub fn from_a_to_b(a: &[char], b: &[char]) -> usize {
    if a.is_empty() {
        return b.len();
    }

    if b.is_empty() {
        return a.len();
    }

    if a[0] == b[0] {
        return from_a_to_b(&a[1..], &b[1..]);
    }

    let delete_cost = delete(a, b);
    let insert_cost = insert(a, b);
    let substitute_cost = substitute(a, b);

    delete_cost.min(insert_cost).min(substitute_cost)
}

pub fn delete(a: &[char], b: &[char]) -> usize {
    1 + from_a_to_b(&a[1..], b)
}

pub fn insert(a: &[char], b: &[char]) -> usize {
    1 + from_a_to_b(a, &b[1..])
}

pub fn substitute(a: &[char], b: &[char]) -> usize {
    1 + from_a_to_b(&a[1..], &b[1..])
}


fn main() {
    let source = "alignment";
    let target = "assignment";

    println!(
        "It's necessary to make {} change(s) to {:?} to get {:?}",
        edit_distance(source, target),
        source,
        target
    );
}

