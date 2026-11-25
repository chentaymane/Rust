pub fn talking(text: &str) -> &str {
    let text = text.trim();

    let yelling = text.chars().any(|c| c.is_alphabetic())
        && text.chars().all(|c| !c.is_alphabetic() || c.is_uppercase());

    if yelling && text.ends_with('?') {
        return "Quiet, I am thinking!";
    } else if yelling {
        return "There is no need to yell, calm down!";
    } else if text.ends_with('?') {
        return "Sure.";
    } else if text.is_empty() {
        return "Just say something!";
    }

    "Interesting"
}