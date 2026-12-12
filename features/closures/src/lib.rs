pub fn first_fifty_even_square() -> Vec<i32> {
    (1i32..=50).map(|x| (x * 2).pow(2)).collect()
}