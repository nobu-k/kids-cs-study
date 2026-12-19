#[track_caller]
fn check(keys: &[&str], size: usize, expected: Vec<bool>) {
    let what = format!("make_filter(&{keys:?}, {size:?})");
    check_equal(&what, make_filter(keys, size), expected);
}

fn test_one_key() {
    check(
        &["ant"],
        10,
        vec![
            true, true, false, false, true, false, false, false, false, false,
        ],
    );
}

fn test_two_keys() {
    check(
        &["ant", "bee"],
        16,
        vec![
            true, true, false, false, false, false, true, false, false, false, true, true, false,
            false, false, false,
        ],
    );
}

fn test_no_keys() {
    check(&[], 4, vec![false, false, false, false]);
}

fn test_the_same_key_twice() {
    check(
        &["cow", "cow"],
        8,
        vec![false, false, true, false, true, false, false, true],
    );
}

fn main() {
    run_tests![
        test_one_key,
        test_two_keys,
        test_no_keys,
        test_the_same_key_twice,
    ];
}
