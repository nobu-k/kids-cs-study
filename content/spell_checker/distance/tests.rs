#[track_caller]
fn check(a: &str, b: &str, expected: usize) {
    check_equal(&format!("distance({a:?}, {b:?})"), distance(a, b), expected);
}

fn test_the_example() {
    check("plan", "lane", 2);
}

fn test_equal_words() {
    check("tree", "tree", 0);
}

fn test_one_change() {
    check("hose", "house", 1);
    check("house", "hose", 1);
    check("mouse", "house", 1);
}

fn test_several_changes() {
    check("kitten", "sitting", 3);
    check("recieve", "receive", 2);
}

fn test_empty_words() {
    check("", "abc", 3);
    check("abc", "", 3);
    check("", "", 0);
}

fn main() {
    run_tests![
        test_the_example,
        test_equal_words,
        test_one_change,
        test_several_changes,
        test_empty_words,
    ];
}
