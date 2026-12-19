#[track_caller]
fn check(own: u32, message: u32, expected: u32) {
    let what = format!("receive({own}, {message})");
    check_equal(&what, receive(own, message), expected);
}

fn test_the_message_is_later() {
    check(1, 2, 3);
    check(0, 10, 11);
}

fn test_the_own_counter_is_later() {
    check(7, 2, 8);
}

fn test_the_same_time() {
    check(4, 4, 5);
}

fn main() {
    run_tests![
        test_the_message_is_later,
        test_the_own_counter_is_later,
        test_the_same_time,
    ];
}
