pub fn pig_latin(text: &str) -> String {
    if text.is_empty() {
        return text.to_string();
    }

    let vowels = "aeiou";
    // let mut res = String::new();

    if vowels.contains(text.chars().next().unwrap()) {
        return format!("{}ay", text);
    }
    
    if text.len() > 2 && text[1..3] == *"qu"{
        return format!("{}{}ay", &text[3..], &text[..3]);
    }

    for (i, c) in text.chars().enumerate() {
        if vowels.contains(c) {
            return format!("{}{}ay", &text[i..], &text[..i]);
        }
    }
    format!("{}ay", text)
}