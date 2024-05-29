pub fn delete_and_backspace(s: &mut String) {
    let mut index: usize = 0;
    while index < s.len() {
        match s.chars().nth(index) {
            Some('-') => {
                if index > 1 {
                    s.remove(index-1);
                    s.remove(index-1);
                    index-=2
                }
            }
            Some('+') => {
                if index < s.len()-2 && s.chars().nth(index+1) != Some('+') {
                    if (index < 1) {
                        index+=1;
                        continue;
                    }
                    s.remove(index);
                    s.remove(index);
                    index-=2;
                }else{
                    index+=1;
                }
            }
            _=> index+= 1,
        }
    }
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