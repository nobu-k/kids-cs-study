/// Brings the elements into a random order.
fn shuffle<T>(things: &mut [T], mut roll: impl FnMut(usize) -> usize) {
    //: begin
    for last in (1..things.len()).rev() {
        things.swap(last, roll(last + 1));
    }
    //: end
}
