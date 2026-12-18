/// Returns the number of moves that a tower of `count` disks needs.
fn count_moves(count: u32) -> u64 {
    //: begin
    if count == 0 {
        return 0;
    }
    2 * count_moves(count - 1) + 1
    //: end
}
