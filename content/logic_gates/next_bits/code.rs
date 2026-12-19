/// Returns the bits that a register stores in the next round.
fn next_bits(stored: &[Bit], new: &[Bit], write: Bit) -> Vec<Bit> {
    //: begin
    let pairs = stored.iter().zip(new);
    pairs.map(|(&old, &bit)| choose(old, bit, write)).collect()
    //: end
}
