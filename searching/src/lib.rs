pub fn search(array: &[i32], key: i32) -> Option<usize> {
    // for (i, _) in array.iter().enumerate() {
    //     if array[i] == key {
    //         return Some(i);
    //     }
    // }
    // None
    array.iter().position(|&x| x == key)
}