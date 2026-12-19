#[track_caller]
fn check(bits: &[bool], key: &str, expected: bool) {
    let what = format!("may_contain(&{bits:?}, {key:?})");
    check_equal(&what, may_contain(bits, key), expected);
}

fn test_keys_that_were_added() {
    check(
        &[
            true, true, false, false, true, true, true, true, false, false,
        ],
        "ant",
        true,
    );
    check(
        &[
            true, true, false, false, true, true, true, true, false, false,
        ],
        "bee",
        true,
    );
}

fn test_certainly_not() {
    check(
        &[
            true, true, false, false, true, true, true, true, false, false,
        ],
        "hen",
        false,
    );
    check(
        &[
            true, true, false, false, true, true, true, true, false, false,
        ],
        "dog",
        false,
    );
    check(
        &[
            true, true, false, false, true, true, true, true, false, false,
        ],
        "cat",
        false,
    );
}

fn test_a_wrong_maybe() {
    check(
        &[
            true, true, false, false, true, true, true, true, false, false,
        ],
        "cow",
        true,
    );
}

fn test_an_empty_filter() {
    check(
        &[
            false, false, false, false, false, false, false, false, false, false,
        ],
        "ant",
        false,
    );
}

fn main() {
    run_tests![
        test_keys_that_were_added,
        test_certainly_not,
        test_a_wrong_maybe,
        test_an_empty_filter,
    ];
}
