#[track_caller]
fn check(parents: &[usize], element: usize, expected: usize) {
    let what = format!("find(&{parents:?}, {element})");
    check_equal(&what, find(parents, element), expected);
}

fn test_a_root() {
    check(&[1, 1, 1, 2, 5, 5], 1, 1);
    check(&[1, 1, 1, 2, 5, 5], 5, 5);
}

fn test_the_parent_is_the_root() {
    check(&[1, 1, 1, 2, 5, 5], 0, 1);
    check(&[1, 1, 1, 2, 5, 5], 4, 5);
}

fn test_several_steps() {
    check(&[1, 1, 1, 2, 5, 5], 3, 1);
    check(&[0, 0, 1, 2, 3, 4], 5, 0);
}

fn test_an_element_without_others() {
    check(&[0, 1, 2], 1, 1);
}

fn main() {
    run_tests![
        test_a_root,
        test_the_parent_is_the_root,
        test_several_steps,
        test_an_element_without_others,
    ];
}
