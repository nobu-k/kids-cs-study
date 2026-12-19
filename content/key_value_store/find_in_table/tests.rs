#[track_caller]
fn check(
    table: &[(&str, &str)],
    index: &[(&str, usize)],
    step: usize,
    key: &str,
    expected: Option<&str>,
) {
    let what = format!("find_in_table(&{table:?}, &{index:?}, {step:?}, {key:?})");
    check_equal(&what, find_in_table(table, index, step, key), expected);
}

fn test_in_the_middle_of_a_block() {
    check(
        &[
            ("ant", "6"),
            ("bee", "6"),
            ("cat", "4"),
            ("cow", "4"),
            ("dog", "4"),
            ("eel", "0"),
        ],
        &[("ant", 0), ("cow", 3)],
        3,
        "dog",
        Some("4"),
    );
}

fn test_the_first_key_of_a_block() {
    check(
        &[("ant", "6"), ("bee", "6"), ("cat", "4")],
        &[("ant", 0), ("cat", 2)],
        2,
        "cat",
        Some("4"),
    );
}

fn test_between_two_keys() {
    check(
        &[("ant", "6"), ("bee", "6"), ("cat", "4")],
        &[("ant", 0), ("cat", 2)],
        2,
        "bug",
        None,
    );
}

fn test_before_the_first_key() {
    check(&[("bee", "6"), ("cat", "4")], &[("bee", 0)], 2, "ant", None);
}

fn test_only_one_block_is_read() {
    check(
        &[("a", "1"), ("b", "2"), ("c", "3"), ("d", "4")],
        &[("a", 0), ("b", 1)],
        1,
        "d",
        None,
    );
}

fn main() {
    run_tests![
        test_in_the_middle_of_a_block,
        test_the_first_key_of_a_block,
        test_between_two_keys,
        test_before_the_first_key,
        test_only_one_block_is_read,
    ];
}
