#[track_caller]
fn check(source: usize, target: usize, expected: bool) {
    let towers = [vec![3, 2], vec![1], vec![]];
    let what = format!("can_move(&{towers:?}, {source}, {target})");
    check_equal(&what, can_move(&towers, source, target), expected);
}

fn test_an_empty_target() {
    check(0, 2, true);
    check(1, 2, true);
}

fn test_an_empty_source() {
    check(2, 0, false);
    check(2, 1, false);
}

fn test_a_larger_disk_below() {
    check(1, 0, true);
}

fn test_a_smaller_disk_below() {
    check(0, 1, false);
}

fn main() {
    run_tests![
        test_an_empty_target,
        test_an_empty_source,
        test_a_larger_disk_below,
        test_a_smaller_disk_below,
    ];
}
