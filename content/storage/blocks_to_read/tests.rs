#[track_caller]
fn check(blocks: &[(i64, i64)], low: i64, high: i64, expected: Vec<usize>) {
    let what = format!("blocks_to_read(&{blocks:?}, {low:?}, {high:?})");
    check_equal(&what, blocks_to_read(blocks, low, high), expected);
}

fn test_the_example() {
    check(
        &[(1, 120), (119, 310), (305, 490), (488, 700)],
        300,
        350,
        vec![1, 2],
    );
}

fn test_exactly_at_the_border() {
    check(&[(1, 10), (11, 20), (21, 30)], 10, 11, vec![0, 1]);
}

fn test_inside_of_one_block() {
    check(&[(1, 100), (101, 200)], 50, 60, vec![0]);
}

fn test_nothing_fits() {
    check(&[(1, 10), (30, 40)], 15, 20, vec![]);
}

fn test_not_sorted() {
    check(&[(1, 900), (3, 950), (2, 800)], 850, 999, vec![0, 1]);
}

fn main() {
    run_tests![
        test_the_example,
        test_exactly_at_the_border,
        test_inside_of_one_block,
        test_nothing_fits,
        test_not_sorted,
    ];
}
