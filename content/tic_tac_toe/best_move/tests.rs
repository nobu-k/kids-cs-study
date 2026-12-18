#[track_caller]
fn check(board: &str, expected: &str) {
    let result = best_move(&board_of(board));
    let what = format!("best_move({board})");
    check_equal(&what, text_of(&result).as_str(), expected);
}

fn test_win() {
    check("XX.OO....", "XXXOO....");
}

fn test_prevent_a_win() {
    check("XX..O....", "XXO.O....");
    check("XOX.O....", "XOX.O..X.");
}

fn test_the_only_good_answer() {
    // After a move into the corner, every answer but the center loses.
    check("X........", "X...O....");
}

/// Plays against every possible opponent, and checks that nobody else wins.
#[track_caller]
fn play(board: &Board, player: char, moves: &mut HashMap<Board, Board>) {
    if let Some(winner) = winner(board) {
        check_equal(&format!("the winner of {}", text_of(board)), winner, player);
    } else if next_player(board) == player && board.contains(&'.') {
        let next = *moves.entry(*board).or_insert_with(|| best_move(board));
        play(&next, player, moves);
    } else {
        for next in next_boards(board) {
            play(&next, player, moves);
        }
    }
}

fn test_never_lose_as_x() {
    play(&board_of("........."), 'X', &mut HashMap::new());
}

fn test_never_lose_as_o() {
    play(&board_of("........."), 'O', &mut HashMap::new());
}

fn test_a_game_against_itself() {
    let mut board = board_of(".........");
    let mut boards = vec![board];
    while winner(&board).is_none() && board.contains(&'.') {
        let next = best_move(&board);
        if !next_boards(&board).contains(&next) {
            panic!(
                "{} is not a board after {}",
                text_of(&next),
                text_of(&board)
            );
        }
        board = next;
        boards.push(board);
    }
    for row in 0..3 {
        let rows = boards.iter().map(|board| {
            let cells = &board[3 * row..3 * row + 3];
            format!("{} {} {}", cells[0], cells[1], cells[2])
        });
        println!("{}", rows.collect::<Vec<String>>().join("   "));
    }
    check_equal("the winner", winner(&board), None);
}

fn main() {
    run_tests![
        test_win,
        test_prevent_a_win,
        test_the_only_good_answer,
        test_never_lose_as_x,
        test_never_lose_as_o,
        test_a_game_against_itself,
    ];
}
