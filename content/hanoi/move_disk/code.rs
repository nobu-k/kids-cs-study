/// Moves the top disk of `source` to `target` and returns true. If that is not
/// allowed, it changes nothing and returns false.
fn move_disk(towers: &mut [Vec<u32>], source: usize, target: usize) -> bool {
    //: begin
    if !can_move(towers, source, target) {
        return false;
    }
    let disk = towers[source].pop().unwrap();
    towers[target].push(disk);
    true
    //: end
}
