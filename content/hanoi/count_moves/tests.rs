#[track_caller]
fn check(count: u32, expected: u64) {
    check_equal(
        &format!("count_moves({count})"),
        count_moves(count),
        expected,
    );
}

fn test_no_disks() {
    check(0, 0);
}

fn test_small_towers() {
    check(1, 1);
    check(2, 3);
    check(3, 7);
}

fn test_ten_disks() {
    check(10, 1023);
}

fn test_the_tower_of_the_legend() {
    check(64, 18446744073709551615);
}

fn main() {
    run_tests![
        test_no_disks,
        test_small_towers,
        test_ten_disks,
        test_the_tower_of_the_legend,
    ];
}
