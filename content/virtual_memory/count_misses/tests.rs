#[track_caller]
fn check(pages: &[usize], slots: usize, expected: usize) {
    let what = format!("count_misses(&{pages:?}, {slots:?})");
    check_equal(&what, count_misses(pages, slots), expected);
}

fn test_two_pages_share_a_slot() {
    check(&[5, 5, 9, 5], 4, 3);
}

fn test_in_order() {
    check(&[0, 0, 0, 1, 1, 1, 2, 2, 2], 4, 3);
}

fn test_one_page_too_many() {
    check(&[0, 1, 2, 3, 4, 0, 1, 2, 3, 4], 4, 7);
}

fn test_jumping_around() {
    check(&[0, 4, 8, 0, 4, 8], 4, 6);
}

fn test_no_pages() {
    check(&[], 4, 0);
}

fn main() {
    run_tests![
        test_two_pages_share_a_slot,
        test_in_order,
        test_one_page_too_many,
        test_jumping_around,
        test_no_pages,
    ];
}
