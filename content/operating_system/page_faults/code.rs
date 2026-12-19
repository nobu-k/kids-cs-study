/// Returns how many pages have to be loaded, with room for `room` pages.
fn page_faults(pages: &[usize], room: usize) -> usize {
    let mut frames: Vec<usize> = Vec::new();
    let mut faults = 0;
    //: bug
    // TODO: go through the pages
    //: begin
    for &page in pages {
        if let Some(index) = frames.iter().position(|&other| other == page) {
            frames.remove(index);
        } else {
            faults += 1;
            if frames.len() == room {
                frames.remove(0);
            }
        }
        frames.push(page);
    }
    //: end
    faults
}
