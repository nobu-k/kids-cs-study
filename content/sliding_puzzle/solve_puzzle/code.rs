/// Returns the boards of a shortest solution, from `board` to GOAL, or `None` if
/// there is none.
fn solve_puzzle(board: &Board) -> Option<Vec<Board>> {
    //: begin
    if !can_be_solved(board) {
        return None;
    }
    let previous = explore(board);
    let mut solution = vec![GOAL];
    let mut step = previous[&GOAL];
    while let Some(board) = step {
        solution.push(board);
        step = previous[&board];
    }
    solution.reverse();
    Some(solution)
    //: end
}
