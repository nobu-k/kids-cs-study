#[track_caller]
fn check(items: &[i32], position: usize, expected: &[i32]) {
    let mut h = heap_with(items);
    h.sift_down(position);
    let what = format!("the items of {items:?} after sift_down({position})");
    check_equal(&what, h.items, expected.to_vec());
}

fn test_sink_to_the_bottom() {
    check(&[7, 3, 2, 8, 4, 5], 0, &[2, 3, 5, 8, 4, 7]);
}

fn test_sink_to_the_left() {
    check(&[9, 1, 2], 0, &[1, 9, 2]);
}

fn test_sink_to_the_right() {
    check(&[9, 2, 1], 0, &[1, 2, 9]);
}

fn test_sink_when_there_is_only_a_left_child() {
    check(&[9, 1], 0, &[1, 9]);
    check(&[5, 1, 2, 3], 0, &[1, 3, 2, 5]);
}

fn test_stop_in_the_middle() {
    check(&[4, 1, 2, 5, 6], 0, &[1, 4, 2, 5, 6]);
}

fn test_stay_when_the_order_is_right() {
    check(&[1, 3, 2, 7, 4], 0, &[1, 3, 2, 7, 4]);
    check(&[1], 0, &[1]);
}

fn test_start_below_the_top() {
    check(&[1, 9, 2, 7, 4], 1, &[1, 4, 2, 7, 9]);
}

fn main() {
    run_tests![
        test_sink_to_the_bottom,
        test_sink_to_the_left,
        test_sink_to_the_right,
        test_sink_when_there_is_only_a_left_child,
        test_stop_in_the_middle,
        test_stay_when_the_order_is_right,
        test_start_below_the_top,
    ];
}
