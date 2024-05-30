pub fn is_armstrong_number(nb: u32) -> Option<u32> {
    let nbr_string: String = nb.to_string();
    let mut res: u32 = 0;
    for n in nbr_string.chars(){
        let n_int: u32 = n.to_digit(10)?;
        let mut fact: u32 = 1;
        for _ in 0..nbr_string.len() {
            fact *= n_int;
        }
        res += fact;
    }
    if res == nb  {
        return Some(nb);
    }
    None
}