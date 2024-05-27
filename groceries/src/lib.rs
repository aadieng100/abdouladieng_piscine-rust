pub fn insert(vec: &mut Vec<String>, val: String) {
    vec.push(val)
}

pub fn at_index(vec: &Vec<String>, index: usize) -> String {
    if let Some(element) = vec.get(index) {
        element.clone()
    }else{
        String::new()
    }
}