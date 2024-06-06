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

// pub fn talking(text: &str) -> &str {
//     println!("{}", text);
//     let trimmed_text = text.trim();

//     if trimmed_text.is_empty() {
//         "Just say something!"
//     } else if trimmed_text.to_lowercase() == trimmed_text.to_uppercase() && trimmed_text.ends_with('?') {
//         "Sure."
//     } else if trimmed_text == trimmed_text.to_uppercase() && trimmed_text.ends_with('?') {
//         "Quiet, I am thinking!"
//     } else if trimmed_text == trimmed_text.to_uppercase() {
//         "There is no need to yell, calm down!"
//     } else if trimmed_text.ends_with('?') {
//         "Sure."
//     } else {
//         "Interesting"
//     }
// }