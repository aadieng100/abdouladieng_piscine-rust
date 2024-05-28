pub fn is_empty(v: &str) -> bool {
    v.is_empty()
}

pub fn is_ascii(v: &str) -> bool {
    v.chars().all(|c| c as u32 <= 127)
}

pub fn contains(v: &str, pat: &str) -> bool {
    v.contains(pat)
}

pub fn split_at(v: &str, index: usize) -> (&str, &str) {
    v.split_at(index)
}

pub fn find(v: &str, pat: char) -> usize {
    match v.chars().position(|c| c == pat) {
        Some(index) => index,
        None => usize::MAX,
    }
}

// pub fn find(v: &str, pat: char) -> usize {
//     v.chars()
//         .position(|c| c == pat)
//         .unwrap_or(usize::MAX) // retourne usize::MAX si le caractère n'est pas trouvé
// }