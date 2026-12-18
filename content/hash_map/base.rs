//: include ../shared/settings.rs

//: baseline Entry, HashMap with buckets and length, new(), len(), bucket_index(key)
/// A key and the value that belongs to it.
struct Entry<V> {
    key: String,
    value: V,
}

/// Finds the value that belongs to a key. The keys are texts.
pub struct HashMap<V> {
    buckets: Vec<Vec<Entry<V>>>,
    /// The number of entries in all buckets.
    length: usize,
}

impl<V> HashMap<V> {
    /// Creates an empty map with 4 buckets.
    pub fn new() -> Self {
        HashMap {
            buckets: empty_buckets(4),
            length: 0,
        }
    }

    /// Returns the number of entries.
    pub fn len(&self) -> usize {
        self.length
    }

    /// Returns the index of the bucket in which `key` belongs.
    fn bucket_index(&self, key: &str) -> usize {
        let count = self.buckets.len() as u64;
        (Self::hash(key) % count) as usize
    }
}

/// Creates `count` empty buckets.
fn empty_buckets<V>(count: usize) -> Vec<Vec<Entry<V>>> {
    (0..count).map(|_| Vec::new()).collect()
}

//: sections
