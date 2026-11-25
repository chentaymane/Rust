pub fn scytale_cipher(message: &str, i: usize) -> String {
    let mut s: Vec<char> = message.chars().collect();
    let mut res = String::new();

    if i == 0 || s.is_empty() {
        return res;
    }

    while s.len() % i != 0 {
        s.push(' ');
    }

    for n in 0..i {
        let mut j = n;

        while j < s.len() {
            res.push(s[j]);
            j += i;
        }
    }

    res.trim_end().to_string()
}