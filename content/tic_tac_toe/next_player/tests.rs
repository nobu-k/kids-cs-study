#[track_caller]
fn check(board: &str, expected: char) {
    let what = format!("next_player({board})");
    check_equal(&what, next_player(&board_of(board)), expected);
}

fn test_x_begins() {
    check(".........", 'X');
}

fn test_o_is_next() {
    check("X........", 'O');
    check("....X....", 'O');
}

fn test_they_take_turns() {
    check("X...O....", 'X');
    check("X..XO....", 'O');
    check("XO.XO...X", 'O');
    check("XOXOXO...", 'X');
}

fn main() {
    run_tests![test_x_begins, test_o_is_next, test_they_take_turns,];
}
