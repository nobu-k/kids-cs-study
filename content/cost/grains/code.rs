/// Returns how many grains belong to a field. The fields are counted from 1.
fn grains(field: usize) -> u64 {
    if field == 1 {
        return 1;
    }
    //: bug
    grains(field - 1) + grains(field - 1)
    //: begin
    let before = grains(field - 1);
    before + before
    //: end
}
