/// Counts the moves from GOAL back to the start. Returns the number of boards found.
#[track_caller]
fn check(start: Board, moves: usize) -> usize {
    let previous = explore(&start);
    let (mut board, mut count) = (GOAL, 0);
    while let Some(next) = previous[&board] {
        board = next;
        count += 1;
        if count > previous.len() {
            panic!("the way back never arrives at the start");
        }
    }
    check_equal("the first board", board, start);
    let what = format!("the number of moves from {start:?}");
    check_equal(&what, count, moves);
    previous.len()
}

fn test_the_solved_board() {
    check_equal("the board before GOAL", explore(&GOAL)[&GOAL], None);
}

fn test_a_few_moves() {
    check([1, 2, 3, 4, 5, 6, 7, 0, 8], 1);
    check([1, 2, 3, 0, 4, 6, 7, 5, 8], 3);
}

fn test_fourteen_moves() {
    check([8, 1, 3, 4, 0, 2, 7, 6, 5], 14);
}

fn test_twenty_moves_without_looking_at_many_boards() {
    let found = check([7, 2, 4, 5, 0, 6, 8, 3, 1], 20);
    if found > 5000 {
        panic!("the search has found {found} boards; does it use the estimate?");
    }
}

fn test_one_of_the_hardest_boards() {
    check([8, 6, 7, 2, 5, 4, 3, 0, 1], 31);
}

fn main() {
    run_tests![
        test_the_solved_board,
        test_a_few_moves,
        test_fourteen_moves,
        test_twenty_moves_without_looking_at_many_boards,
        test_one_of_the_hardest_boards,
    ];
}
