#[track_caller]
fn check(position: usize, length: usize, size: usize, expected: Vec<(usize, usize, usize)>) {
    let what = format!("pieces({position:?}, {length:?}, {size:?})");
    check_equal(&what, pieces(position, length, size), expected);
}

fn test_two_blocks() {
    check(6, 10, 8, vec![(0, 6, 2), (1, 0, 8)]);
}

fn test_inside_of_one_block() {
    check(17, 3, 8, vec![(2, 1, 3)]);
}

fn test_whole_blocks() {
    check(8, 16, 8, vec![(1, 0, 8), (2, 0, 8)]);
}

fn test_a_long_part() {
    check(5, 20, 8, vec![(0, 5, 3), (1, 0, 8), (2, 0, 8), (3, 0, 1)]);
}

fn test_nothing() {
    check(5, 0, 8, vec![]);
}

fn main() {
    run_tests![
        test_two_blocks,
        test_inside_of_one_block,
        test_whole_blocks,
        test_a_long_part,
        test_nothing,
    ];
}
