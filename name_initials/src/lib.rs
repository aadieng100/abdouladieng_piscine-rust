pub fn initials(names: Vec<&str>) -> Vec<String> {
    let mut result: Vec<String> = Vec::new();

    for name in names {
        let words: Vec<&str> = name.split_whitespace().collect();
        let mut initial = String::new();

        for word in words {
            if let Some(first_char) = word.chars().next() {
                initial.push(first_char);
                initial.push_str(". ")                
            }
        }
        result.push(initial.trim().to_string());
    }
    result
}

// for (i,word) in words.iter().enumerate() {
//     if let Some(first_char) = word.chars().next() {
//         initial.push(first_char);
//         initial.push('.');
//         if i != words.len()-1 {
//             initial.push(' ')
//         }
//     }
// }