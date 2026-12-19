/// Returns the frame that has to go, and the bits afterwards.
fn choose_frame(used: &[bool], hand: usize) -> (usize, Vec<bool>) {
    let mut used = used.to_vec();
    let mut hand = hand;
    //: bug
    // TODO: write your code here
    //: begin
    while used[hand] {
        used[hand] = false;
        hand = (hand + 1) % used.len();
    }
    //: end
    (hand, used)
}
