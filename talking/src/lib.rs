pub fn talking(text: &str) -> &str {
    println!("{}", text);
    match text.trim() {
        "" => "Just say something!",
        t if t.to_lowercase() == t.to_uppercase() && t.ends_with('?') => "Sure.",
        t if t == t.to_uppercase() && t.ends_with('?') => "Quiet, I am thinking!",
        t if t == t.to_uppercase() => "There is no need to yell, calm down!",
        t if t.ends_with('?') => "Sure.",
        _ => "Interesting"
    }
}
