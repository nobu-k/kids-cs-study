/// Returns the paths of all files that are visible, sorted.
fn list_files<'a>(layers: &[BTreeMap<&'a str, Option<&str>>]) -> Vec<&'a str> {
    let mut files = BTreeMap::new();
    //: bug
    // TODO: begin with the last layer
    files.insert("", ());
    //: begin
    for layer in layers.iter().rev() {
        for (path, content) in layer {
            if content.is_none() {
                files.remove(path);
            } else {
                files.insert(*path, ());
            }
        }
    }
    //: end
    files.into_keys().collect()
}
