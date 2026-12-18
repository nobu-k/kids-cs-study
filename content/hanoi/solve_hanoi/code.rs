/// Returns the towers before the first move, and after each move.
fn solve_hanoi(count: u32) -> Vec<Vec<Vec<u32>>> {
    //: begin
    let mut towers = new_towers(count);
    let mut situations = vec![towers.clone()];
    for (source, target) in find_moves(count, 0, 2, 1) {
        move_disk(&mut towers, source, target);
        situations.push(towers.clone());
    }
    situations
    //: end
}
