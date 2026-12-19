#[track_caller]
fn check(waits: &BTreeMap<u32, u32>, expected: Option<u32>) {
    let what = format!("find_victim(&{waits:?})");
    check_equal(&what, find_victim(waits), expected);
}

fn test_a_circle_of_two() {
    check(&BTreeMap::from([(1, 2), (2, 1), (3, 1)]), Some(2));
}

fn test_a_circle_of_three() {
    check(&BTreeMap::from([(4, 7), (7, 5), (5, 4)]), Some(7));
}

fn test_only_waiting() {
    check(&BTreeMap::from([(1, 2), (2, 3)]), None);
}

fn test_nobody_waits() {
    check(&BTreeMap::from([]), None);
}

fn test_two_circles() {
    check(
        &BTreeMap::from([(1, 2), (2, 1), (5, 6), (6, 5), (9, 1)]),
        Some(6),
    );
}

fn main() {
    run_tests![
        test_a_circle_of_two,
        test_a_circle_of_three,
        test_only_waiting,
        test_nobody_waits,
        test_two_circles,
    ];
}
