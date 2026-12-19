/// Returns the parts of the path, or `None` if it leaves the folder.
fn safe_path(path: &str) -> Option<Vec<&str>> {
    //: begin
    let mut parts = Vec::new();
    for part in path.split('/') {
        match part {
            ".." => {
                parts.pop()?;
            }
            "" | "." => {}
            _ => parts.push(part),
        }
    }
    Some(parts)
    //: end
}
