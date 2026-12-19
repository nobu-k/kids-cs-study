/// Returns how many pages are loaded, when the newest page is dropped.
fn count_loads(pages: &[u32], room: usize) -> usize {
    let mut kept = Vec::new();
    let mut loads = 0;
    //: bug
    // TODO: go through the pages
    kept.push(0);
    //: begin
    for page in pages {
        if !kept.contains(page) {
            loads += 1;
            if kept.len() == room {
                kept.pop();
            }
            kept.push(*page);
        }
    }
    //: end
    loads
}
