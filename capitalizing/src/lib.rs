pub fn capitalize_first(input: &str) -> String {
    let mut c = input.chars();
    match c.next() {
        None => String::new(),
        Some(first) => first.to_uppercase().collect::<String>() + c.as_str(),
    }
}

pub fn title_case(input: &str) -> String {
    input
        .split_whitespace()
        .map(|word| capitalize_first(word))
        .collect::<Vec<String>>()
        .join(" ")
}

// pub fn title_case(input: &str) -> String {
//     let words: Vec<String> = input.split_whitespace().map(|a| a.to_string()).collect();
//     let mut res: Vec<String> = Vec::new() ;
//     for word in words.iter() {
//         res.push(capitalize_first(word));
//     }
//     res.join(" ")
// }

pub fn change_case(input: &str) -> String {
    input
        .chars()
        .map(|c| {
            if c.is_uppercase() {
                c.to_lowercase().collect::<String>()
            } else {
                c.to_uppercase().collect::<String>()
            }
        })
        .collect::<String>()
}
