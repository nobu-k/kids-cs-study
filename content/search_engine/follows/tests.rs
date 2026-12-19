#[track_caller]
fn check(first: &[usize], second: &[usize], expected: Vec<usize>) {
    let what = format!("follows(&{first:?}, &{second:?})");
    check_equal(&what, follows(first, second), expected);
}

fn test_new_york() {
    check(&[1, 4], &[2], vec![1]);
}

fn test_several_times() {
    check(&[0, 5, 9], &[1, 3, 10], vec![0, 9]);
}

fn test_in_the_wrong_order() {
    check(&[2], &[1], vec![]);
}

fn test_not_next_to_each_other() {
    check(&[1], &[3], vec![]);
}

fn test_the_same_word_twice() {
    check(&[3, 4, 5], &[3, 4, 5], vec![3, 4]);
}

fn main() {
    run_tests![
        test_new_york,
        test_several_times,
        test_in_the_wrong_order,
        test_not_next_to_each_other,
        test_the_same_word_twice,
    ];
}
