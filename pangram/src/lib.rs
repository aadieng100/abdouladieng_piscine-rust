pub fn is_pangram(s: &str) -> bool {
    let mut alphabet_tab = [false; 26];
    for c in s.chars().filter(|&charac| charac.is_ascii_alphabetic()) {
        let idx = (c.to_ascii_lowercase() as u8 - b'a') as usize;
        alphabet_tab[idx] = true
    }
    alphabet_tab.iter().all(|&x| x)
}