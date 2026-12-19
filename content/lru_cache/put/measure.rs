/// A simple cache: a vector of pairs, with the most recently used one at the beginning.
struct ListCache {
    capacity: usize,
    pairs: Vec<(String, i64)>,
}

impl ListCache {
    fn put(&mut self, key: &str, value: i64) {
        if let Some(position) = self.pairs.iter().position(|pair| pair.0 == key) {
            self.pairs.remove(position);
        } else if self.pairs.len() == self.capacity {
            self.pairs.pop();
        }
        self.pairs.insert(0, (key.to_owned(), value));
    }
}

fn keys_for(capacity: usize) -> Vec<String> {
    random_numbers(10000)
        .iter()
        .map(|number| (number % (2 * capacity as i64)).to_string())
        .collect()
}

fn fill_cache(capacity: usize) -> std::time::Duration {
    let keys = keys_for(capacity);
    let mut cache = Cache::new(capacity);
    time_of(|| keys.iter().for_each(|key| cache.put(key, 1)))
}

fn fill_list_cache(capacity: usize) -> std::time::Duration {
    let keys = keys_for(capacity);
    let mut cache = ListCache {
        capacity,
        pairs: Vec::new(),
    };
    time_of(|| keys.iter().for_each(|key| cache.put(key, 1)))
}

fn measure_all() {
    measure(
        "Storing 10000 values in a cache with capacity n",
        "n",
        &[50, 100, 200, 400, 600, 800],
        &[
            ("hash map and linked list", fill_cache),
            ("ordinary list", fill_list_cache),
        ],
    );
}
