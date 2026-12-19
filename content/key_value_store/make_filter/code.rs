/// Returns the bits of a Bloom filter for the keys.
fn make_filter(keys: &[&str], size: usize) -> Vec<bool> {
    let mut bits = vec![false; size];
    //: bug
    // TODO: set the bits of each key
    //: begin
    for key in keys {
        for position in positions_of(key, size) {
            bits[position] = true;
        }
    }
    //: end
    bits
}
