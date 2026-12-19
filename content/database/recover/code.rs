#[derive(Debug, Clone, Copy)]
enum Entry {
    /// The number of the transaction, the key and the new value.
    Set(u32, &'static str, i32),
    /// The transaction is complete.
    Commit(u32),
}

/// Returns the data after all complete transactions.
fn recover(log: &[Entry]) -> BTreeMap<&'static str, i32> {
    //: begin
    let is_complete = |transaction: u32| {
        let mut entries = log.iter();
        entries.any(|entry| matches!(entry, Entry::Commit(other) if *other == transaction))
    };
    let mut data = BTreeMap::new();
    for &entry in log {
        match entry {
            Entry::Set(transaction, key, value) if is_complete(transaction) => {
                data.insert(key, value);
            }
            _ => {}
        }
    }
    data
    //: end
}
