pub fn scytale_cipher(message: String, i: u32) -> String {
    let tab_chars: Vec<char> = message.chars().collect();

    let mut tab_chars_chunked = Vec::new();

    for chunk in tab_chars.chunks(i as usize) {
        let mut tab_str = chunk.to_vec();
        if tab_str.len() < i as usize {
            while tab_str.len() < i as usize {
                tab_str.push(' ');
            }
        }
        tab_chars_chunked.push(tab_str);
    }

    let mut res = String::new();

    for idx in 0..i as usize {
        for tab in tab_chars_chunked.iter() {
            res.push(tab[idx])
        }
    }

    res.trim().to_string()
}
