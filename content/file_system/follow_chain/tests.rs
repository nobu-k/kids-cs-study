#[track_caller]
fn check(following: &[Option<usize>], first: usize, expected: Vec<usize>) {
    let what = format!("follow_chain(&{following:?}, {first:?})");
    check_equal(&what, follow_chain(following, first), expected);
}

fn test_four_blocks() {
    check(
        &[None, None, Some(5), None, Some(3), Some(4)],
        2,
        vec![2, 5, 4, 3],
    );
}

fn test_one_block() {
    check(&[None, None, Some(5), None, Some(3), Some(4)], 0, vec![0]);
}

fn test_two_files_on_one_disk() {
    check(&[Some(2), Some(3), None, Some(4), None], 0, vec![0, 2]);
    check(&[Some(2), Some(3), None, Some(4), None], 1, vec![1, 3, 4]);
}

fn main() {
    run_tests![test_four_blocks, test_one_block, test_two_files_on_one_disk,];
}
