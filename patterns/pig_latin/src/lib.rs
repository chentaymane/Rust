pub fn pig_latin(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();

    for (i, c) in chars.iter().enumerate() {
        if i == 0 && is_vowel(&c.to_string()) {
            return text.to_string() + "ay";

        } else if i + 2 < chars.len()
            && chars[i + 1] == 'q'
            && chars[i + 2] == 'u'
        {
            return format!(
                "{}{}ay",
                chars[i + 3..].iter().collect::<String>(),
                chars[..i + 3].iter().collect::<String>()
            );

        } else if !is_vowel(&c.to_string()) {
            for (k, v) in chars[i..].iter().enumerate() {
                if is_vowel(&v.to_string()) {
                    let pos = i + k;

                    return format!(
                        "{}{}ay",
                        chars[pos..].iter().collect::<String>(),
                        chars[..pos].iter().collect::<String>()
                    );
                }
            }
        }
    }

    String::new()
}

pub fn is_vowel(s :&str) -> bool {
    let vowel =vec!["a","e","i","o","u"];

     for a in vowel {
        if s.contains(a) {
            return true;
        }
    }
    false
}


// fn main() {
//     println!("{}", pig_latin("igloo"));
//     println!("{}", pig_latin("apple"));
//     println!("{}", pig_latin("hello"));
//     println!("{}", pig_latin("square"));
//     println!("{}", pig_latin("xenon"));
//     println!("{}", pig_latin("chair"));
//     println!("{}", pig_latin("queen"));
// }
