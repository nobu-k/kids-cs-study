/// Returns the boards that can be reached from `board` with one move.
fn next_boards(board: &Board) -> Vec<Board> {
    let gap = board.iter().position(|&tile| tile == 0).unwrap();
    let (row, column) = (gap / 3, gap % 3);
    //: begin
    let mut result = Vec::new();
    if row > 0 {
        result.push(swapped(board, gap, gap - 3));
    }
    if row < 2 {
        result.push(swapped(board, gap, gap + 3));
    }
    if column > 0 {
        result.push(swapped(board, gap, gap - 1));
    }
    if column < 2 {
        result.push(swapped(board, gap, gap + 1));
    }
    result
    //: end
}
