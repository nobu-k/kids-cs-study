#[track_caller]
fn check(data: &[u8], expected: Vec<(u32, String)>) {
    let what = format!("read_rows(&{data:?})");
    check_equal(&what, read_rows(data), expected);
}

fn test_one_row() {
    check(
        &[0, 0, 1, 44, 4, 69, 109, 109, 97],
        vec![(300, "Emma".to_string())],
    );
}

fn test_two_rows() {
    check(
        &[0, 0, 1, 44, 4, 69, 109, 109, 97, 0, 0, 0, 7, 2, 71, 111],
        vec![(300, "Emma".to_string()), (7, "Go".to_string())],
    );
}

fn test_an_empty_name_in_the_middle() {
    check(
        &[0, 0, 0, 1, 1, 65, 0, 0, 0, 2, 0, 0, 0, 0, 3, 1, 67],
        vec![
            (1, "A".to_string()),
            (2, "".to_string()),
            (3, "C".to_string()),
        ],
    );
}

fn test_no_rows() {
    check(&[], vec![]);
}

fn main() {
    run_tests![
        test_one_row,
        test_two_rows,
        test_an_empty_name_in_the_middle,
        test_no_rows,
    ];
}
