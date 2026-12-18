#[track_caller]
fn check(board: &str, expected: &[&str]) {
    let boards = next_boards(&board_of(board));
    let texts: Vec<String> = boards.iter().map(text_of).collect();
    let expected = expected.iter().map(|text| text.to_string()).collect();
    check_equal(&format!("next_boards({board})"), texts, expected);
}

fn test_one_empty_cell() {
    check("XOXXOOOX.", &["XOXXOOOXX"]);
}

fn test_it_is_the_turn_of_x() {
    check("XOXOXO...", &["XOXOXOX..", "XOXOXO.X.", "XOXOXO..X"]);
}

fn test_it_is_the_turn_of_o() {
    check("XOXOX.O.X", &["XOXOXOO.X", "XOXOX.OOX"]);
}

fn test_the_first_move() {
    let boards = next_boards(&board_of("........."));
    check_equal("the number of boards after the first move", boards.len(), 9);
    check_equal("the first one", text_of(&boards[0]).as_str(), "X........");
    check_equal("the last one", text_of(&boards[8]).as_str(), "........X");
}

fn test_no_empty_cell() {
    check("XOXXOOOXX", &[]);
}

fn main() {
    run_tests![
        test_one_empty_cell,
        test_it_is_the_turn_of_x,
        test_it_is_the_turn_of_o,
        test_the_first_move,
        test_no_empty_cell,
    ];
}
