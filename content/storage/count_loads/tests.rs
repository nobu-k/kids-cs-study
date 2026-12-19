#[track_caller]
fn check(pages: &[u32], room: usize, expected: usize) {
    let what = format!("count_loads(&{pages:?}, {room:?})");
    check_equal(&what, count_loads(pages, room), expected);
}

fn test_a_table_is_read_twice() {
    check(&[1, 2, 3, 4, 1, 2, 3, 4], 3, 6);
}

fn test_enough_room() {
    check(&[1, 2, 3, 1, 2, 3], 3, 3);
}

fn test_three_times() {
    check(&[1, 2, 3, 4, 5, 1, 2, 3, 4, 5, 1, 2, 3, 4, 5], 4, 9);
}

fn test_room_for_one_page() {
    check(&[1, 1, 2, 2, 1], 1, 3);
}

fn test_no_pages() {
    check(&[], 3, 0);
}

fn main() {
    run_tests![
        test_a_table_is_read_twice,
        test_enough_room,
        test_three_times,
        test_room_for_one_page,
        test_no_pages,
    ];
}
