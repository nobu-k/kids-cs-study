fn keys_for(count: usize) -> Vec<String> {
    (0..count).map(|number| format!("key{number}")).collect()
}

/// Returns 1000 of the keys, in random order.
fn wanted(keys: &[String]) -> Vec<String> {
    random_numbers(1000)
        .iter()
        .map(|number| keys[*number as usize % keys.len()].clone())
        .collect()
}

fn with_hash_map(count: usize) -> std::time::Duration {
    let keys = keys_for(count);
    let mut map = HashMap::new();
    for key in &keys {
        map.insert(key, 1);
    }
    let wanted = wanted(&keys);
    time_of(|| wanted.iter().filter_map(|key| map.get(key)).sum::<i32>())
}

/// Compares the key with one entry after the other.
fn with_list(count: usize) -> std::time::Duration {
    let keys = keys_for(count);
    let entries: Vec<(String, i32)> = keys.iter().map(|key| (key.clone(), 1)).collect();
    let wanted = wanted(&keys);
    let get = |wanted: &String| entries.iter().find(|(key, _)| key == wanted);
    time_of(|| {
        wanted
            .iter()
            .filter_map(get)
            .map(|entry| entry.1)
            .sum::<i32>()
    })
}

fn measure_all() {
    measure(
        "Looking up 1000 keys in a map with n entries",
        "n",
        &[100, 500, 1000, 2000, 4000],
        &[("hash map", with_hash_map), ("list of entries", with_list)],
    );
}
