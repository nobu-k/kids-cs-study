//: include ../shared/settings.rs

//: provided BTreeMap: a map that is sorted by its keys
use std::collections::BTreeMap;

//: provided positions_of: three bits for a key, for the Bloom filter
/// Returns three positions below `size` that always belong to this key.
fn positions_of(key: &str, size: usize) -> [usize; 3] {
    let mut number = 7;
    for letter in key.chars() {
        number = (number * 31 + letter as usize) % 1000003;
    }
    [number % size, (number / 7) % size, (number / 59) % size]
}

//: sections
