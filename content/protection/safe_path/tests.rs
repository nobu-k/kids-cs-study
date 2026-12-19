#[track_caller]
fn check(path: &str, expected: Option<Vec<&str>>) {
    let what = format!("safe_path({path:?})");
    check_equal(&what, safe_path(path), expected);
}

fn test_a_normal_path() {
    check("photos/cat.png", Some(vec!["photos", "cat.png"]));
}

fn test_out_of_the_folder() {
    check("photos/../../../etc/passwords", None);
}

fn test_up_and_down_again() {
    check("photos/../texts/./a.txt", Some(vec!["texts", "a.txt"]));
}

fn test_out_and_in_again() {
    check("../server/cat.png", None);
}

fn test_strange_but_harmless() {
    check("//photos///cat.png", Some(vec!["photos", "cat.png"]));
    check("photos/..", Some(vec![]));
}

fn main() {
    run_tests![
        test_a_normal_path,
        test_out_of_the_folder,
        test_up_and_down_again,
        test_out_and_in_again,
        test_strange_but_harmless,
    ];
}
