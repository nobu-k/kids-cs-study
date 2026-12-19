#[track_caller]
fn check(key: u32, expected: bool) {
    let tree = example();
    let what = format!("contains(&{}, {key})", text_of(&tree));
    check_equal(&what, contains(&tree, key), expected);
}

fn test_in_the_root() {
    check(20, true);
    check(50, true);
}

fn test_in_the_leaves() {
    check(5, true);
    check(35, true);
    check(70, true);
}

fn test_not_in_the_tree() {
    for key in [1, 15, 45, 55, 99] {
        check(key, false);
    }
}

fn main() {
    run_tests![test_in_the_root, test_in_the_leaves, test_not_in_the_tree];
}
