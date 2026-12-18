/// Creates a map with the given number of buckets and (key, value) pairs.
fn map_of(pairs: &[(&str, i32)], buckets: usize) -> HashMap<i32> {
    let mut result = HashMap {
        buckets: empty_buckets(buckets),
        length: 0,
    };
    for &(key, value) in pairs {
        let index = result.bucket_index(key);
        result.buckets[index].push(Entry {
            key: key.to_string(),
            value,
        });
        result.length += 1;
    }
    result
}

/// Returns all entries as (key, value) pairs, sorted by key.
fn entries(map: &HashMap<i32>) -> Vec<(&str, i32)> {
    let mut pairs: Vec<(&str, i32)> = map
        .buckets
        .iter()
        .flatten()
        .map(|entry| (entry.key.as_str(), entry.value))
        .collect();
    pairs.sort();
    pairs
}

/// Checks that every entry is in the bucket in which its key belongs.
#[track_caller]
fn check_buckets(map: &HashMap<i32>) {
    for (i, bucket) in map.buckets.iter().enumerate() {
        for entry in bucket {
            let what = format!("the bucket of {:?}", entry.key);
            check_equal(&what, i, map.bucket_index(&entry.key));
        }
    }
}
