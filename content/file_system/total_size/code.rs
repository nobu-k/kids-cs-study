/// Returns the size of a file, or of everything in a folder.
fn total_size(folders: &BTreeMap<&str, Vec<&str>>, sizes: &BTreeMap<&str, u64>, name: &str) -> u64 {
    //: begin
    match sizes.get(name) {
        Some(size) => *size,
        None => folders[name]
            .iter()
            .map(|inner| total_size(folders, sizes, inner))
            .sum(),
    }
    //: end
}
