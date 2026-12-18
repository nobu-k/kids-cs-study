#[track_caller]
fn check(before: [&[u32]; 3], source: usize, target: usize, after: [&[u32]; 3], moved: bool) {
    let mut towers = before.map(|tower| tower.to_vec());
    let result = move_disk(&mut towers, source, target);
    let what = format!("the towers {before:?} after moving from {source} to {target}");
    check_equal(&what, towers, after.map(|tower| tower.to_vec()));
    check_equal("the returned value", result, moved);
}

fn test_to_an_empty_peg() {
    check([&[3, 2, 1], &[], &[]], 0, 2, [&[3, 2], &[], &[1]], true);
}

fn test_to_a_larger_disk() {
    check([&[3], &[2], &[1]], 2, 1, [&[3], &[2, 1], &[]], true);
}

fn test_to_a_smaller_disk() {
    check([&[3, 2], &[], &[1]], 0, 2, [&[3, 2], &[], &[1]], false);
}

fn test_no_disk_to_move() {
    check([&[2, 1], &[], &[]], 1, 2, [&[2, 1], &[], &[]], false);
}

fn main() {
    run_tests![
        test_to_an_empty_peg,
        test_to_a_larger_disk,
        test_to_a_smaller_disk,
        test_no_disk_to_move,
    ];
}
