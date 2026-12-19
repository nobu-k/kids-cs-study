#[track_caller]
fn check(address: usize, bits: usize, expected: (usize, usize)) {
    let what = format!("split_address({address:?}, {bits:?})");
    check_equal(&what, split_address(address, bits), expected);
}

fn test_the_example() {
    check(8195, 12, (2, 3));
}

fn test_the_first_page() {
    check(100, 12, (0, 100));
    check(0, 12, (0, 0));
}

fn test_the_end_of_a_page() {
    check(4095, 12, (0, 4095));
    check(4096, 12, (1, 0));
}

fn test_tiny_pages() {
    check(13, 2, (3, 1));
}

fn main() {
    run_tests![
        test_the_example,
        test_the_first_page,
        test_the_end_of_a_page,
        test_tiny_pages,
    ];
}
