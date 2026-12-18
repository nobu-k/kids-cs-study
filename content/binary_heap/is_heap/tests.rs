#[track_caller]
fn check(items: &[i32], expected: bool) {
    let what = format!("is_heap() for {items:?}");
    check_equal(&what, heap_with(items).is_heap(), expected);
}

fn test_a_heap() {
    check(&[1, 3, 2, 7, 4, 9, 5, 8, 7], true);
}

fn test_a_sorted_list_is_a_heap() {
    check(&[1, 2, 3, 4, 5, 6], true);
}

fn test_equal_elements_are_allowed() {
    check(&[2, 2, 2, 2], true);
}

fn test_a_wrong_left_child() {
    check(&[3, 1, 4], false);
    check(&[1, 3, 2, 2, 4], false);
}

fn test_a_wrong_right_child() {
    check(&[3, 4, 1], false);
    check(&[1, 3, 2, 7, 2], false);
}

fn test_tiny_heaps() {
    check(&[], true);
    check(&[1], true);
}

fn main() {
    run_tests![
        test_a_heap,
        test_a_sorted_list_is_a_heap,
        test_equal_elements_are_allowed,
        test_a_wrong_left_child,
        test_a_wrong_right_child,
        test_tiny_heaps,
    ];
}
