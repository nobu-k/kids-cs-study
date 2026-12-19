/// Returns the real address, or `None` if the page does not exist.
fn walk(directory: &BTreeMap<u32, BTreeMap<u32, u32>>, address: u32) -> Option<u32> {
    //: begin
    let (page, offset) = (address / 4096, address % 4096);
    let table = directory.get(&(page / 1024))?;
    let frame = table.get(&(page % 1024))?;
    Some(frame * 4096 + offset)
    //: end
}
