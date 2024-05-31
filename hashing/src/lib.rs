use std::collections::HashMap;

pub fn mean(list: &Vec<i32>) -> f64 {
    let sum: i32 = list.iter().sum();
    let count = list.len();
    if count == 0 {
        return 0.0;
    }
    sum as f64 / count as f64
}

pub fn median(list: &Vec<i32>) -> i32 {
    let mut sorted_list = list.clone();
    sorted_list.sort();
    let len = list.len();
    if list.len() == 0 {
        return 0;
    }
    if len % 2 == 1 {
        sorted_list[len/2]
    }else{
        let mid1 = sorted_list[len / 2 - 1];
        let mid2 = sorted_list[len/2];
        (mid1 + mid2) / 2
    }
}

pub fn mode(list: &Vec<i32>) -> i32 {
    let mut oc = HashMap::new();
    let mut max_key = 0;
    let mut max_val: i32 = 0;
    for &value in list {
        *oc.entry(value).or_insert(0) += 1;
    }
    for (key, val) in oc {
        if val > max_val {
            max_key = key;
            max_val = val;
        }
    }
    max_key
    // oc.into_iter().max_by_key(|&(_, val)| val).map(|(_,val)| val).unwrap_or(0)
}