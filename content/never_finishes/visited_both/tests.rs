#[track_caller]
fn check(first: &[u64], second: &[u64], expected: usize) {
    check_equal(
        &format!("visited_both(&{first:?}, &{second:?})"),
        visited_both(first, second),
        expected,
    );
}

fn test_some_in_both() {
    check(&[7, 3, 12, 5], &[5, 8, 7], 2);
}

fn test_nobody_in_both() {
    check(&[1, 2], &[3, 4], 0);
}

fn test_the_same_visitors() {
    check(&[1, 2, 3], &[3, 1, 2], 3);
}

fn test_an_empty_concert() {
    check(&[], &[1, 2], 0);
    check(&[1, 2], &[], 0);
}

/// Half of the visitors of the first concert come again.
fn two_concerts(visitors: usize) -> usize {
    let visitors = visitors as u64;
    let first: Vec<u64> = (0..visitors).collect();
    let second: Vec<u64> = (visitors / 2..visitors / 2 + visitors).collect();
    visited_both(&first, &second)
}

fn test_a_festival() {
    check_finishes(
        "visitors",
        &[2000, 4000, 8000, 16_000, 8_000_000],
        two_concerts,
        4_000_000,
    );
}

fn main() {
    run_tests![
        test_some_in_both,
        test_nobody_in_both,
        test_the_same_visitors,
        test_an_empty_concert,
        test_a_festival,
    ];
}
