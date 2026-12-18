/// Returns the moves (from, to) that bring `count` disks from `source` to `target`.
fn find_moves(count: u32, source: usize, target: usize, spare: usize) -> Vec<(usize, usize)> {
    //: begin
    if count == 0 {
        return Vec::new();
    }
    let mut moves = find_moves(count - 1, source, spare, target);
    moves.push((source, target));
    moves.extend(find_moves(count - 1, spare, target, source));
    moves
    //: end
}
