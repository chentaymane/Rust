pub fn get_diamond(c: char) -> Vec<String> {
    let mut res = Vec::new();
    let n = c as u8 - b'A';

    for i in 0..=n * 2 {
        let x = if i <= n { i } else { 2 * n - i };

        let spaces = (n - x) as usize;
        let letter = (b'A' + x) as char;

        let mut line = " ".repeat(spaces);
        line.push(letter);

        if x > 0 {
            line += &" ".repeat((2 * x - 1) as usize);
            line.push(letter);
        }

        line += &" ".repeat(spaces);
        res.push(line);
    }

    res
}