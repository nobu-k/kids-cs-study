/// Returns the number of the file with this path, or `None`.
fn look_up(folders: &BTreeMap<u32, BTreeMap<&str, u32>>, path: &str) -> Option<u32> {
    //: begin
    let mut number = 0;
    for name in path.split('/').filter(|name| !name.is_empty()) {
        number = *folders.get(&number)?.get(name)?;
    }
    Some(number)
    //: end
}
