/// Creates a cache without using its methods. The first pair is the most recently used one.
fn cache_of(capacity: usize, pairs: &[(&str, i64)]) -> Cache {
    let mut cache = Cache::new(capacity);
    for (key, value) in pairs {
        let index = cache.entries.len();
        let previous = cache.entries[ENDS].previous;
        cache.entries.push(Entry {
            key: key.to_string(),
            value: *value,
            previous,
            next: ENDS,
        });
        cache.entries[previous].next = index;
        cache.entries[ENDS].previous = index;
        cache.indexes.insert(key.to_string(), index);
    }
    cache
}

/// Returns the entries as text, from the most to the least recently used one.
fn describe(cache: &Cache) -> String {
    let walk = |next: fn(&Entry) -> usize| {
        let mut result = Vec::new();
        let mut index = next(&cache.entries[ENDS]);
        while index != ENDS && result.len() < 100 {
            result.push(index);
            index = next(&cache.entries[index]);
        }
        result
    };
    let entries = walk(|entry| entry.next);
    let mut backwards = walk(|entry| entry.previous);
    backwards.reverse();
    let keys = |indexes: &[usize]| {
        let keys: Vec<&str> = indexes
            .iter()
            .map(|&i| cache.entries[i].key.as_str())
            .collect();
        keys.join(" ")
    };
    if entries != backwards {
        let (forward, back) = (keys(&entries), keys(&backwards));
        return format!("different lists: {forward} by next, but {back} by previous");
    }
    let text = |&i: &usize| format!("{}={}", cache.entries[i].key, cache.entries[i].value);
    entries.iter().map(text).collect::<Vec<String>>().join(" ")
}
