fn small(n: u64) -> String {
    let ones = [
        "zero", "one", "two", "three", "four",
        "five", "six", "seven", "eight", "nine",
        "ten", "eleven", "twelve", "thirteen",
        "fourteen", "fifteen", "sixteen",
        "seventeen", "eighteen", "nineteen",
    ];

    let tens = [
        "", "", "twenty", "thirty", "forty",
        "fifty", "sixty", "seventy", "eighty", "ninety",
    ];

    if n < 20 {
        return ones[n as usize].to_string();
    }

    if n % 10 == 0 {
        return tens[(n / 10) as usize].to_string();
    }

    format!(
        "{}-{}",
        tens[(n / 10) as usize],
        ones[(n % 10) as usize]
    )
}

pub fn spell(n: u64) -> String {
    if n < 100 {
        return small(n);
    }

    if n < 1000 {
        let mut res = format!("{} hundred", small(n / 100));

        if n % 100 != 0 {
            res += &format!(" {}", small(n % 100));
        }

        return res;
    }

    if n < 1_000_000 {
        let mut res = format!("{} thousand", spell(n / 1000));

        if n % 1000 != 0 {
            res += &format!(" {}", spell(n % 1000));
        }

        return res;
    }

    "one million".to_string()
}