//: include ../shared/settings.rs

//: baseline Entry, Cache (capacity, indexes, entries), ENDS, new(capacity), len()
use std::collections::HashMap;

/// The index of a special entry that is always there. It connects both ends of the
/// list: its next entry is the most recently used one, and its previous entry is the
/// least recently used one. In an empty list, it is its own neighbor.
const ENDS: usize = 0;

/// A key and its value. Each entry knows the indexes of its neighbors in the list.
struct Entry {
    key: String,
    value: i64,
    previous: usize,
    next: usize,
}

/// Remembers a limited number of values. Forgets the least recently used one first.
pub struct Cache {
    capacity: usize,
    /// Finds the index of the entry for a key.
    indexes: HashMap<String, usize>,
    /// All entries, in no particular order. Their fields previous and next form the list.
    entries: Vec<Entry>,
}

impl Cache {
    /// Creates an empty cache with room for `capacity` entries (at least 1).
    pub fn new(capacity: usize) -> Self {
        let ends = Entry {
            key: String::new(),
            value: 0,
            previous: ENDS,
            next: ENDS,
        };
        Cache {
            capacity,
            indexes: HashMap::new(),
            entries: vec![ends],
        }
    }

    /// Returns the number of entries.
    pub fn len(&self) -> usize {
        self.indexes.len()
    }
}

//: sections
