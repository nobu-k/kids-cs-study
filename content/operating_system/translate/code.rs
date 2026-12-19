/// Returns the real address, or `None` if the page is not in the memory.
fn translate(page_table: &HashMap<usize, usize>, address: usize) -> Option<usize> {
    //: begin
    let frame = page_table.get(&(address / 100))?;
    Some(frame * 100 + address % 100)
    //: end
}
