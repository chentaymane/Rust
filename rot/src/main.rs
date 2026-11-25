pub fn rotate(input: &str, key: i8) -> String {
    let mut res = String::new();

    for c in input.chars() {
        if c.is_ascii_alphabetic() {
            let mut n = c as i32 + key as i32;

            let (min, max) = if c.is_ascii_uppercase() {
                (65, 90)
            } else {
                (97, 122)
            };

            while n > max {
                n -= 26;
            }

            while n < min {
                n += 26;
            }

            res.push(char::from_u32(n as u32).unwrap());
        } else {
            res.push(c);
        }
    }

    res
}