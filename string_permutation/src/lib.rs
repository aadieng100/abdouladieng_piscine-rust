use std::collections::HashMap;

// pub fn is_permutation(s1: &str, s2: &str) -> bool {
//     let mut map1 = HashMap::new();
//     let mut map2 = HashMap::new();
//     s1.chars().for_each(|c| {
//         *map1.entry(c).or_insert(0) += 1;
//     });
//     s2.chars().for_each(|c| {
//         *map2.entry(c).or_insert(0) += 1;
//     });
//     map1 == map2
// }


// pub fn is_permutation(s1: &str, s2: &str) -> bool {
//     let mut count_chars = |s: &str| -> HashMap<char, usize> {
//         let mut map = HashMap::new();
//         s.chars().for_each(|c| {
//             *map.entry(c).or_insert(0) += 1;
//         });
//         map
//     };

//     count_chars(s1) == count_chars(s2)
// }

pub fn is_permutation(s1: &str, s2: &str) -> bool {
    let count_words = |s: &str| -> HashMap<char, usize> {
        s.chars().fold(HashMap::new(), |mut map, c| {
            *map.entry(c).or_insert(0) +=1;
            map
        })
    };
    count_words(s1) == count_words(s2)
}