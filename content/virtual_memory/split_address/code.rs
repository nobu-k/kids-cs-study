/// Returns the page of an address, and the offset in this page.
fn split_address(address: usize, bits: usize) -> (usize, usize) {
    //: begin
    let size = 1 << bits;
    (address / size, address % size)
    //: end
}
