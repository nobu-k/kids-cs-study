#[track_caller]
fn check(directory: &BTreeMap<u32, BTreeMap<u32, u32>>, address: u32, expected: Option<u32>) {
    let what = format!("walk(&{directory:?}, {address:?})");
    check_equal(&what, walk(directory, address), expected);
}

fn test_the_first_table() {
    check(
        &BTreeMap::from([(0, BTreeMap::from([(5, 7)]))]),
        20483,
        Some(28675),
    );
}

fn test_the_second_table() {
    check(
        &BTreeMap::from([(0, BTreeMap::from([(5, 7)])), (1, BTreeMap::from([(0, 3)]))]),
        4194305,
        Some(12289),
    );
}

fn test_no_entry() {
    check(
        &BTreeMap::from([(0, BTreeMap::from([(5, 7)]))]),
        24576,
        None,
    );
}

fn test_no_table() {
    check(
        &BTreeMap::from([(0, BTreeMap::from([(5, 7)]))]),
        8388608,
        None,
    );
}

fn main() {
    run_tests![
        test_the_first_table,
        test_the_second_table,
        test_no_entry,
        test_no_table,
    ];
}
