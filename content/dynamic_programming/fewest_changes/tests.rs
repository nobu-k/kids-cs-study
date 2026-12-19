#[track_caller]
fn check(letter_a: char, letter_b: char, neighbors: [usize; 3], expected: usize) {
    let [diagonal, above, left] = neighbors;
    check_equal(
        &format!("fewest_changes({letter_a:?}, {letter_b:?}, {diagonal}, {above}, {left})"),
        fewest_changes(letter_a, letter_b, diagonal, above, left),
        expected,
    );
}

fn test_equal_letters() {
    check('a', 'a', [2, 3, 3], 2);
}

fn test_replace() {
    check('h', 'm', [0, 1, 1], 1);
}

fn test_delete() {
    check('p', 'l', [4, 2, 3], 3);
}

fn test_insert() {
    // From "plan" to "lane".
    check('n', 'e', [2, 3, 1], 2);
}

fn main() {
    run_tests![test_equal_letters, test_replace, test_delete, test_insert];
}
