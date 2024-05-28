pub fn first_subword(mut s: String) -> String {
    let mut final_str = String::new();
    for c in s.chars() {
        if c.is_uppercase() && !final_str.is_empty() || !c.is_alphabetic() && !final_str.is_empty() || c.is_whitespace() && !final_str.is_empty() {
            break;
        }
        final_str.push(c);
    }
    final_str
}