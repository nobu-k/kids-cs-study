#[track_caller]
fn check(rows: usize, columns: usize, cells: &[(usize, usize)], expected: &[&[u8]]) {
    let what = format!("mark_cells({rows}, {columns}, &{cells:?})");
    let expected: Vec<Vec<u8>> = expected.iter().map(|row| row.to_vec()).collect();
    check_equal(&what, mark_cells(rows, columns, cells), expected);
}

fn test_no_cells() {
    check(2, 3, &[], &[&[0, 0, 0], &[0, 0, 0]]);
}

fn test_one_cell() {
    check(
        3,
        4,
        &[(0, 1)],
        &[&[0, 1, 0, 0], &[0, 0, 0, 0], &[0, 0, 0, 0]],
    );
}

fn test_two_cells() {
    check(2, 2, &[(0, 0), (1, 1)], &[&[1, 0], &[0, 1]]);
}

fn test_the_same_row() {
    check(2, 3, &[(1, 0), (1, 2)], &[&[0, 0, 0], &[1, 0, 1]]);
}

fn main() {
    run_tests![
        test_no_cells,
        test_one_cell,
        test_two_cells,
        test_the_same_row,
    ];
}
