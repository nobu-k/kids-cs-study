#[track_caller]
fn check(slots: &[(usize, usize)], length: usize, page_size: usize, expected: Option<usize>) {
    let what = format!("find_place(&{slots:?}, {length:?}, {page_size:?})");
    check_equal(&what, find_place(slots, length, page_size), expected);
}

fn test_the_first_row() {
    check(&[], 20, 100, Some(80));
}

fn test_the_next_row_goes_in_front() {
    check(&[(80, 20), (70, 10)], 15, 100, Some(55));
}

fn test_it_fits_exactly() {
    check(&[(80, 20), (70, 10)], 58, 100, Some(12));
}

fn test_no_room_for_the_slot() {
    check(&[(80, 20), (70, 10)], 59, 100, None);
    check(&[(4, 96)], 1, 100, None);
}

fn test_the_last_slot_is_not_the_lowest_row() {
    check(&[(60, 10), (90, 10), (70, 20)], 10, 100, Some(50));
}

fn main() {
    run_tests![
        test_the_first_row,
        test_the_next_row_goes_in_front,
        test_it_fits_exactly,
        test_no_room_for_the_slot,
        test_the_last_slot_is_not_the_lowest_row,
    ];
}
