#[track_caller]
fn check(disks: &[Option<Vec<u8>>], expected: Vec<u8>) {
    let what = format!("rebuild(&{disks:?})");
    check_equal(&what, rebuild(disks), expected);
}

fn test_the_disk_in_the_middle() {
    check(
        &[Some(vec![0, 1, 1, 0]), None, Some(vec![1, 0, 1, 0])],
        vec![1, 1, 0, 0],
    );
}

fn test_the_first_disk() {
    check(
        &[
            None,
            Some(vec![68, 69, 70]),
            Some(vec![1, 2, 3]),
            Some(vec![4, 5, 6]),
        ],
        vec![65, 66, 67],
    );
}

fn test_the_parity_itself() {
    check(&[Some(vec![5, 6]), Some(vec![1, 1]), None], vec![4, 7]);
}

fn test_two_disks_are_copies() {
    check(&[None, Some(vec![9, 8])], vec![9, 8]);
}

fn main() {
    run_tests![
        test_the_disk_in_the_middle,
        test_the_first_disk,
        test_the_parity_itself,
        test_two_disks_are_copies,
    ];
}
