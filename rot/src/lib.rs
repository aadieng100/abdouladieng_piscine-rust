pub fn rotate(input: &str, key: i8) -> String {
    let normalized_key = ((key % 26) + 26) % 26;
    input.chars().map(|c| rotate_char(c, normalized_key)).collect()
}

fn rotate_char(c: char, k: i8) -> char {
    if c.is_ascii_lowercase() {
        let base = 'a' as u8;
        let rotated = ((c as u8 - base + k as u8) % 26) + base;
        rotated as char
    } else if c.is_ascii_uppercase() {
        let base = 'A' as u8;
        let rotated = ((c as u8 - base + k as u8) % 26) + base;
        rotated as char
    } else {
        c
    }
}

