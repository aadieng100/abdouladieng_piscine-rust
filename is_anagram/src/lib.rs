// pub fn is_anagram(s1: &str, s2: &str) -> bool {
//     if s1.len() != s2.len() {
//         return false;
//     }
//     let mut count1 = HashMap::new();
//     let mut count2 = HashMap::new();

//     for c in s1.chars() {
//         *count1.entry(c).or_insert(0) += 1;
//     }

//     for c in s2.chars() {
//         *count2.entry(c).or_insert(0) += 1;
//     }

//     count1 == count2
// }

pub fn is_anagram(s1: &str, s2: &str) -> bool {

    let mut chars1: Vec<char> = s1.to_lowercase().chars().collect();
    let mut chars2: Vec<char> = s2.to_lowercase().chars().collect();

    chars1.sort_unstable();
    chars2.sort_unstable();

    chars1 == chars2
}


