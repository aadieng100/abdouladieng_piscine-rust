pub fn transform_and_save_on_heap(s: String) -> Box<Vec<u32>> {
    let vec = s
        .split_whitespace()
        .map(|num| {
            if num.ends_with("k") {
                let n: f32 = num.trim_end_matches("k").parse().unwrap();
                (n * 1000.0) as u32
            } else {
                num.parse::<u32>().unwrap()
            }
        })
        .collect();
    Box::new(vec)
}
pub fn take_value_ownership(a: Box<Vec<u32>>) -> Vec<u32> {
    *a
}
