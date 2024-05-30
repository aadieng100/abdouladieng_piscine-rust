use std::result;

pub fn is_armstrong_number(nb: u32) -> Option<u32> {
    let nbr_string: String = nb.to_string();
    let mut result: u32 = 0;
    for n in nbr_string.chars(){
        let n_int = n.to_digit(10)?;
        let mut fact: i32 = 1;
        for power in 0..nbr_string.len() {
            fact *= n_int;
        }
        result += fact;
    }
    if result == nb  {
        return Some(nb);
    }
    None
}