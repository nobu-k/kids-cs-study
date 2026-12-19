#[derive(Debug)]
enum Item {
    /// A file with its size.
    File(u64),
    /// The files and folders in a folder.
    Folder(Vec<Item>),
}

/// Returns the size of a file or a folder.
fn total_size(item: &Item) -> u64 {
    //: begin
    match item {
        Item::File(size) => *size,
        Item::Folder(items) => items.iter().map(total_size).sum(),
    }
    //: end
}
