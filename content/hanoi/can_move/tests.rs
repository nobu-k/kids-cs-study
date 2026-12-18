#[track_caller]
fn check(towers: [&[u32]; 3], source: usize, target: usize, expected: bool) {
    let what = format!("can_move(&{towers:?}, {source}, {target})");
    let towers = towers.map(|tower| tower.to_vec());
    check_equal(&what, can_move(&towers, source, target), expected);
}

fn test_an_empty_target() {
    check([&[3, 2], &[1], &[]], 0, 2, true);
    check([&[3, 2], &[1], &[]], 1, 2, true);
}

fn test_an_empty_source() {
    check([&[3, 2], &[1], &[]], 2, 0, false);
    check([&[3, 2], &[1], &[]], 2, 1, false);
}

fn test_a_larger_disk_below() {
    check([&[3, 2], &[1], &[]], 1, 0, true);
}

fn test_a_smaller_disk_below() {
    check([&[3, 2], &[1], &[]], 0, 1, false);
}

fn test_only_the_top_disks_matter() {
    check([&[3, 1], &[2], &[]], 0, 1, true);
    check([&[3, 1], &[2], &[]], 1, 0, false);
}

fn main() {
    run_tests![
        test_an_empty_target,
        test_an_empty_source,
        test_a_larger_disk_below,
        test_a_smaller_disk_below,
        test_only_the_top_disks_matter,
    ];
}
