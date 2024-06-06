pub fn number_logic(num: u32) -> bool {
    let num_string = num.to_string();
    let len_num_string = num_string.len() as u32;

    let sums: u32 = num_string.chars()
    .map(|c| c.to_digit(10).unwrap().pow(len_num_string))
    .sum();

    sums == num
}