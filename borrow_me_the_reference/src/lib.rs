pub fn delete_and_backspace(s: &mut String) {
    let mut result: String = String::new();
    let mut index: usize = 0;
    let mut step = 0;
    while index < s.len() {
        if s[index..].starts_with('-') {
            result.pop();
        }else if s[index..].starts_with('+') {
            step += 1;
        }else{
            index+=step;
            step=0;
            result.push(s.chars().nth(index).unwrap());
        }
        index+=1
    }
    *s = result;
}

pub fn do_operations(v: &mut Vec<String>) {
    for element in v.iter_mut() {
        let mut parts: Vec<&str> = element.split('+').collect();
        if parts.len() != 2 {
            parts =  element.split('-').collect();
            let res: i32 = parts[0].parse::<i32>().unwrap() - parts[1].parse::<i32>().unwrap();
            *element = res.to_string();
            continue;
         }
         let res: i32 = parts[0].parse::<i32>().unwrap() + parts[1].parse::<i32>().unwrap();
         *element = res.to_string();
    }
}