#[track_caller]
fn check(counts: &BTreeMap<u32, u32>, file: u32, expected: BTreeMap<u32, u32>) {
    let what = format!("remove_name(&{counts:?}, {file:?})");
    check_equal(&what, remove_name(counts, file), expected);
}

fn test_another_name_is_left() {
    check(
        &BTreeMap::from([(9, 2), (12, 1)]),
        9,
        BTreeMap::from([(9, 1), (12, 1)]),
    );
}

fn test_the_last_name() {
    check(
        &BTreeMap::from([(9, 2), (12, 1)]),
        12,
        BTreeMap::from([(9, 2)]),
    );
}

fn test_the_last_file() {
    check(&BTreeMap::from([(5, 1)]), 5, BTreeMap::from([]));
}

fn main() {
    run_tests![
        test_another_name_is_left,
        test_the_last_name,
        test_the_last_file,
    ];
}
