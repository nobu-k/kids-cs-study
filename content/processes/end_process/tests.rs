#[track_caller]
fn check(parents: &BTreeMap<u32, u32>, process: u32, expected: BTreeMap<u32, u32>) {
    let what = format!("end_process(&{parents:?}, {process:?})");
    check_equal(&what, end_process(parents, process), expected);
}

fn test_one_orphan() {
    check(
        &BTreeMap::from([(20, 1), (31, 20)]),
        20,
        BTreeMap::from([(31, 1)]),
    );
}

fn test_grandchildren_keep_their_parent() {
    check(
        &BTreeMap::from([(20, 1), (31, 20), (45, 31), (46, 20)]),
        20,
        BTreeMap::from([(31, 1), (45, 31), (46, 1)]),
    );
}

fn test_no_children() {
    check(
        &BTreeMap::from([(20, 1), (31, 20)]),
        31,
        BTreeMap::from([(20, 1)]),
    );
}

fn main() {
    run_tests![
        test_one_orphan,
        test_grandchildren_keep_their_parent,
        test_no_children,
    ];
}
