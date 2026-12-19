#[track_caller]
fn check(first: &[u32], second: &[u32], expected: &[u32]) {
    let what = format!("merge_counts(&{first:?}, &{second:?})");
    check_equal(&what, merge_counts(first, second), expected.to_vec());
}

fn test_the_example() {
    check(&[9, 2, 0], &[7, 5, 1], &[9, 5, 1]);
}

fn test_the_order_does_not_matter() {
    check(&[7, 5, 1], &[9, 2, 0], &[9, 5, 1]);
}

fn test_twice_does_no_harm() {
    check(&[9, 5, 1], &[7, 5, 1], &[9, 5, 1]);
    check(&[9, 5, 1], &[9, 5, 1], &[9, 5, 1]);
}

fn test_three_computers() {
    let (tokyo, paris, lima) = ([9, 2, 0], [7, 5, 1], [0, 0, 4]);
    let one = merge_counts(&merge_counts(&tokyo, &paris), &lima);
    let other = merge_counts(&lima, &merge_counts(&paris, &tokyo));
    check_equal("the likes if Tokyo begins", one, vec![9, 5, 4]);
    check_equal("the likes if Lima begins", other, vec![9, 5, 4]);
}

fn main() {
    run_tests![
        test_the_example,
        test_the_order_does_not_matter,
        test_twice_does_no_harm,
        test_three_computers,
    ];
}
