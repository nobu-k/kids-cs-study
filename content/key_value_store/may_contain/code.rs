/// Returns whether the key may have been added to the filter.
fn may_contain(bits: &[bool], key: &str) -> bool {
    //: begin
    positions_of(key, bits.len())
        .iter()
        .all(|&position| bits[position])
    //: end
}
