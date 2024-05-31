pub fn edit_distance(source: &str, target: &str) -> usize {
    if source.is_empty() {
        return target.len();
    }
    if target.is_empty() {
        return source.len();
    }

    let cost = if source.chars().next() == target.chars().next() {
        0
    } else {
        1
    };

    [
        edit_distance(&source[1..], target) + 1,
        edit_distance(source, &target[1..]) + 1,
        edit_distance(&source[1..], &target[1..]) + cost,
    ]
    .iter()
    .copied()
    .min()
    .unwrap()
}
