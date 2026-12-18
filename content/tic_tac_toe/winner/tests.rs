#[track_caller]
fn check(board: &str, expected: Option<char>) {
    let what = format!("winner({board})");
    check_equal(&what, winner(&board_of(board)), expected);
}

fn test_a_row() {
    check("XXXOO....", Some('X'));
    check("XX.OOOX..", Some('O'));
}

fn test_a_column() {
    check("OX.OX..X.", Some('X'));
    check("X.OX.O.XO", Some('O'));
}

fn test_a_diagonal() {
    check("XO.OX...X", Some('X'));
    check("XXO.O.OX.", Some('O'));
}

fn test_nobody_has_won() {
    check(".........", None);
    check("XX.OO....", None);
    check("XOXXOOOXX", None);
}

fn main() {
    run_tests![
        test_a_row,
        test_a_column,
        test_a_diagonal,
        test_nobody_has_won,
    ];
}
