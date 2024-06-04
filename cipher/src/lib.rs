
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct CipherError {
    validation: bool,
    expected: String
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
    if original.len() != ciphered.len() {
        return Some(Err(CipherError{validation: false, expected: ciphered.to_string()}));
    }

    for (c1, c2) in original.chars().zip(ciphered.chars()) {
        if !is_cypher(c1, c2) {
           return Some(Err(CipherError{validation: false, expected: ciphered.to_string()}));
        }
    }
    Some(Ok(true))
}

pub fn is_cypher(c1: char, c2: char) -> bool {
    if c1.is_ascii_alphabetic() && c2.is_ascii_alphabetic() {
        if c1.is_ascii_lowercase() {
            if c2 != (b'z' - (c1 as u8 - b'a')) as char {
                return false;
            }
        }else {
            if c2 != (b'Z' - (c1 as u8 - b'A')) as char {
                return false;
            }
        }
    }else if c1 != c2 {
        return false;
    }
    true
}