use std::collections::HashMap;

pub fn word_frequency_counter(words: Vec<&str>) -> HashMap<&str, usize> {
    let mut map = HashMap::new();
    for word in words {
        if map.contains_key(word) {
            map.entry(word).and_modify(|v| *v +=1);
            continue;
        }
        map.insert(word, 1);
    }
    map
}

pub fn nb_distinct_words(frequency_count: &HashMap<&str, usize>) -> usize {
    frequency_count.len()
}