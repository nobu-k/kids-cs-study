#[track_caller]
fn check(number: u32, name: &str, expected: Vec<u8>) {
    let what = format!("write_row({number:?}, {name:?})");
    check_equal(&what, write_row(number, name), expected);
}

fn test_a_short_name() {
    check(300, "Emma", vec![0, 0, 1, 44, 4, 69, 109, 109, 97]);
}

fn test_a_large_number() {
    check(
        1000000,
        "Kokoro",
        vec![0, 15, 66, 64, 6, 75, 111, 107, 111, 114, 111],
    );
}

fn test_an_empty_name() {
    check(7, "", vec![0, 0, 0, 7, 0]);
}

fn test_letters_with_two_bytes() {
    check(5, "Čapek", vec![0, 0, 0, 5, 6, 196, 140, 97, 112, 101, 107]);
}

fn main() {
    run_tests![
        test_a_short_name,
        test_a_large_number,
        test_an_empty_name,
        test_letters_with_two_bytes,
    ];
}
