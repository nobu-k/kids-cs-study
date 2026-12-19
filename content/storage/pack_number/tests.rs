#[track_caller]
fn check(number: u64, expected: Vec<u8>) {
    let what = format!("pack_number({number:?})");
    check_equal(&what, pack_number(number), expected);
}

fn test_one_byte() {
    check(5, vec![5]);
    check(0, vec![0]);
    check(127, vec![127]);
}

fn test_two_bytes() {
    check(300, vec![172, 2]);
    check(128, vec![128, 1]);
    check(16383, vec![255, 127]);
}

fn test_three_bytes() {
    check(16384, vec![128, 128, 1]);
    check(1000000, vec![192, 132, 61]);
}

fn main() {
    run_tests![test_one_byte, test_two_bytes, test_three_bytes];
}
