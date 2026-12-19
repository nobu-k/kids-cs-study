#[track_caller]
fn check(pages: &[usize], room: usize, expected: usize) {
    let what = format!("page_faults(&{pages:?}, {room})");
    check_equal(&what, page_faults(pages, room), expected);
}

fn test_the_example() {
    check(&[1, 2, 1, 3, 4, 1], 3, 4);
}

fn test_the_oldest_page_goes() {
    check(&[1, 2, 3, 1, 4, 2], 3, 5);
}

fn test_enough_room() {
    check(&[1, 2, 3, 1, 2, 3, 1, 2, 3], 3, 3);
}

fn test_one_page_too_many() {
    // With a single page less, every access is a page fault.
    check(&[1, 2, 3, 1, 2, 3, 1, 2, 3], 2, 9);
}

fn main() {
    run_tests![
        test_the_example,
        test_the_oldest_page_goes,
        test_enough_room,
        test_one_page_too_many,
    ];
}
