pub fn get_diamond(c: char) -> Vec<String> {
    let mut diamond = Vec::new();
    let n = c as usize - 'A' as usize;

    for i in 0..=n {
        let mut line = String::new();
        let char = (i as u8 + 'A' as u8) as char;
        let outer_spaces = n - i;
        let inner_spaces = if i == 0 { 0 } else { 2 * i - 1 };
        
        line.push_str(&" ".repeat(outer_spaces));
        line.push(char);
        if inner_spaces > 0 {
            line.push_str(&" ".repeat(inner_spaces));
            line.push(char);
        }
        line.push_str(&" ".repeat(outer_spaces));
        
        diamond.push(line);
    }

    let mut bottom_half = diamond.clone();
    bottom_half.pop();
    bottom_half.reverse();

    diamond.extend(bottom_half);
    
    diamond
}