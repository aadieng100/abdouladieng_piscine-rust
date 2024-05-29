pub fn arrange_phrase(phrase: &str) -> String {
    let mut tab: Vec<String> = phrase.split_whitespace().map(|s| s.to_string()).collect();
    let mut final_tab: Vec<String> = vec![String::from(""); tab.len()];

    for word in tab.iter_mut() {
        if let Some(idx) = word.find(char::is_numeric) {
            let nbr = word.chars().nth(idx).unwrap();
            word.remove(idx);
            let index = nbr.to_digit(10).unwrap_or(0) as usize;
            final_tab[index-1] = word.to_string();
        }
    }
    return final_tab.join(" ");
}
