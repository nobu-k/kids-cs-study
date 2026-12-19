#[track_caller]
fn check(number: usize, expected: &str) {
    let followers = [("fox", 2), ("river", 1), ("forest", 3)];
    let what = format!("choose(&{followers:?}, {number})");
    check_equal(&what, choose(&followers, number), expected);
}

fn test_the_first_word() {
    check(0, "fox");
    check(1, "fox");
}

fn test_in_the_middle() {
    check(2, "river");
}

fn test_the_last_word() {
    check(3, "forest");
    check(5, "forest");
}

fn test_a_single_word() {
    check_equal(
        "choose(&[(\"owl\", 1)], 0)",
        choose(&[("owl", 1)], 0),
        "owl",
    );
}

fn main() {
    run_tests![
        test_the_first_word,
        test_in_the_middle,
        test_the_last_word,
        test_a_single_word,
    ];
}
