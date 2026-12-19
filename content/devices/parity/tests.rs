#[track_caller]
fn check(disks: &[Vec<u8>], expected: Vec<u8>) {
    let what = format!("parity(&{disks:?})");
    check_equal(&what, parity(disks), expected);
}

fn test_single_bits() {
    check(&[vec![0, 1, 1, 0], vec![1, 1, 0, 0]], vec![1, 0, 1, 0]);
}

fn test_whole_bytes() {
    check(
        &[vec![65, 66, 67], vec![68, 69, 70], vec![1, 2, 3]],
        vec![4, 5, 6],
    );
}

fn test_one_disk() {
    check(&[vec![7, 8]], vec![7, 8]);
}

fn test_two_equal_disks() {
    check(&[vec![5, 6], vec![5, 6]], vec![0, 0]);
}

fn main() {
    run_tests![
        test_single_bits,
        test_whole_bytes,
        test_one_disk,
        test_two_equal_disks,
    ];
}
