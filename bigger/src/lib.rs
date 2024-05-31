use std::collections::HashMap;

// pub fn bigger(h: HashMap<&str, i32>) -> i32 {
//     let mut max = 0;
//     for (_, val) in h {
//         if val > max {
//             max = val;
//         } 
//     }
//     max
// }

pub fn bigger(h: HashMap<&str, i32>) -> i32 {
    *h.values().max().unwrap_or(&i32::MIN)
}