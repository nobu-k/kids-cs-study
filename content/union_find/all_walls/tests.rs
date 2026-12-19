#[track_caller]
fn check(width: usize, height: usize, expected: &[(usize, usize)]) {
    let mut walls = all_walls(width, height);
    walls.sort();
    check_equal(
        &format!("all_walls({width}, {height}), sorted"),
        &walls[..],
        expected,
    );
}

fn test_the_example() {
    check(
        3,
        2,
        &[(0, 1), (0, 3), (1, 2), (1, 4), (2, 5), (3, 4), (4, 5)],
    );
}

fn test_a_single_row() {
    check(4, 1, &[(0, 1), (1, 2), (2, 3)]);
}

fn test_a_single_column() {
    check(1, 3, &[(0, 1), (1, 2)]);
}

fn test_a_single_cell() {
    check(1, 1, &[]);
}

fn test_the_number_of_walls() {
    check_equal(
        "the number of walls with 10 x 7 cells",
        all_walls(10, 7).len(),
        123,
    );
}

fn main() {
    run_tests![
        test_the_example,
        test_a_single_row,
        test_a_single_column,
        test_a_single_cell,
        test_the_number_of_walls,
    ];
}
