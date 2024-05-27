pub fn insert(vec: &mut Vec<String>, val: String) {
    vec.push(val)
}

pub fn at_index(vec: &Vec<String>, index: usize) -> String {
    if let Some(element) = vec.get(index-1) {
        element.clone()
    }else{
        String::new()
    }
}