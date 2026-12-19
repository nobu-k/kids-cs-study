#[track_caller]
fn check(direct: &[u32], indirect: &[u32], index: usize, expected: Option<u32>) {
    let what = format!("find_block(&{direct:?}, &{indirect:?}, {index:?})");
    check_equal(&what, find_block(direct, indirect, index), expected);
}

fn test_in_the_inode() {
    check(&[17, 18, 25], &[31, 32, 40, 41], 1, Some(18));
}

fn test_in_the_second_table() {
    check(&[17, 18, 25], &[31, 32, 40, 41], 3, Some(31));
    check(&[17, 18, 25], &[31, 32, 40, 41], 6, Some(41));
}

fn test_after_the_end() {
    check(&[17, 18, 25], &[31, 32, 40, 41], 7, None);
}

fn test_a_short_file() {
    check(&[17], &[], 0, Some(17));
    check(&[17], &[], 1, None);
}

fn main() {
    run_tests![
        test_in_the_inode,
        test_in_the_second_table,
        test_after_the_end,
        test_a_short_file,
    ];
}
