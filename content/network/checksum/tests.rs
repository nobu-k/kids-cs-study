#[track_caller]
fn check(message: &[u8], expected: u8) {
    check_equal(
        &format!("checksum(&{message:?})"),
        checksum(message),
        expected,
    );
}

fn test_a_small_sum() {
    check(b"Hi!", 210);
}

fn test_a_large_sum() {
    check(&[200, 100], 44);
    check(&[255; 10], 246);
}

fn test_an_empty_message() {
    check(b"", 0);
}

fn test_a_flipped_bit_is_found() {
    let message = b"The train leaves at 9:00";
    for bit in 0..8 {
        let mut broken = message.to_vec();
        broken[0] ^= 1 << bit;
        let what = "is the checksum of the broken message different?";
        check_equal(what, checksum(&broken) != checksum(message), true);
    }
}

fn main() {
    run_tests![
        test_a_small_sum,
        test_a_large_sum,
        test_an_empty_message,
        test_a_flipped_bit_is_found,
    ];
}
