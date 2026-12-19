/// Returns the content of a file, as seen from the top layer.
fn read_file<'a>(layers: &[BTreeMap<&str, Option<&'a str>>], path: &str) -> Option<&'a str> {
    //: begin
    let first = layers.iter().find_map(|layer| layer.get(path));
    first.copied().flatten()
    //: end
}
