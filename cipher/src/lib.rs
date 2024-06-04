
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct CipherError {
    pub validation: bool,
    pub expected: String
}
impl CipherError {
    pub fn new(validation: bool, expected: String) -> CipherError {
        CipherError{
            validation,
            expected
        }
    }
}
pub fn cipher(original: &str, ciphered: &str) -> Option<Result<bool, CipherError>> {
    if original.is_empty() || ciphered.is_empty() {
        return None;
    }

    let atbash = |c: char| -> char {
        match c {
            'A'..='Z' => ('Z' as u8 - (c as u8 - 'A' as u8)) as char,
            'a'..= 'z' => ('z' as u8 - (c as u8 - 'a' as u8)) as char,
            _=> c
        }
    };

    let expected_cipher: String = original.chars().map(atbash).collect();

    if expected_cipher == ciphered {
        Some(Ok(true))
    }else{
        Some(Err(CipherError::new(false, expected_cipher)))
    }

    // if original.len() != ciphered.len() {
    //     return Some(Err(CipherError::new(false, ciphered.to_string())));
    // }

    // for (c1, c2) in original.chars().zip(ciphered.chars()) {
    //     if !is_cypher(c1, c2) {
    //        return Some(Err(CipherError::new(false, ciphered.to_string())));
    //     }
    // }
    // Some(Ok(true))
}

// pub fn is_cypher(c1: char, c2: char) -> bool {
//     if c1.is_ascii_alphabetic() && c2.is_ascii_alphabetic() {
//         if c1.is_ascii_lowercase() {
//             return c2 == (b'z' - (c1 as u8 - b'a') as u8) as char;
//         } else if c1.is_ascii_uppercase() {
//             return c2 == (b'Z' - (c1 as u8 - b'A') as u8) as char;
//         }
//     } else if c1 != c2 {
//         return false;
//     }
//     true
// }
