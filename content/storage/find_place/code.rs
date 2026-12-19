/// Returns the start of a new row on the page, or `None` if there is no room.
fn find_place(slots: &[(usize, usize)], length: usize, page_size: usize) -> Option<usize> {
    //: begin
    let end = slots
        .iter()
        .map(|&(start, _)| start)
        .min()
        .unwrap_or(page_size);
    let slots_end = 4 * (slots.len() + 1);
    if slots_end + length > end {
        return None;
    }
    Some(end - length)
    //: end
}
