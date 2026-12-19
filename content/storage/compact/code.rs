/// Returns the slots after all rows have been pushed to the end of the page.
fn compact(slots: &[Option<(usize, usize)>], page_size: usize) -> Vec<Option<(usize, usize)>> {
    let mut result = Vec::new();
    let mut end = page_size;
    //: bug
    // TODO: go through the slots
    //: begin
    for slot in slots {
        if let Some((_, length)) = slot {
            end -= length;
            result.push(Some((end, *length)));
        } else {
            result.push(None);
        }
    }
    //: end
    result
}
