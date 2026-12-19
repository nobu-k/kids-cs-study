#[track_caller]
fn check(erased: &[u32], used: &[bool], expected: Option<usize>) {
    let what = format!("choose_block(&{erased:?}, &{used:?})");
    check_equal(&what, choose_block(erased, used), expected);
}

fn test_the_example() {
    check(&[900, 12, 870, 35], &[true, true, false, false], Some(3));
}

fn test_several_are_equal() {
    check(&[5, 3, 3], &[false, false, false], Some(1));
}

fn test_no_block_is_free() {
    check(&[1, 2], &[true, true], None);
}

fn test_only_one_is_free() {
    check(&[99, 1, 1], &[false, true, true], Some(0));
}

fn main() {
    run_tests![
        test_the_example,
        test_several_are_equal,
        test_no_block_is_free,
        test_only_one_is_free,
    ];
}
