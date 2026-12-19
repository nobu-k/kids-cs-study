#[track_caller]
fn check(matches: u64, pages: u64, expected: &str) {
    let what = format!("scan_or_index({matches:?}, {pages:?})");
    check_equal(&what, scan_or_index(matches, pages), expected);
}

fn test_one_row() {
    check(1, 10000, "index");
}

fn test_a_few_rows() {
    check(500, 10000, "index");
}

fn test_most_rows() {
    check(800000, 10000, "scan");
}

fn test_both_cost_the_same() {
    check(300, 300, "scan");
}

fn test_no_rows() {
    check(0, 5, "index");
}

fn main() {
    run_tests![
        test_one_row,
        test_a_few_rows,
        test_most_rows,
        test_both_cost_the_same,
        test_no_rows,
    ];
}
