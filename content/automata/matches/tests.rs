#[track_caller]
fn check(pattern: &str, text: &str, expected: bool) {
    let result = matches(pattern.as_bytes(), text.as_bytes());
    check_equal(&format!("matches({pattern:?}, {text:?})"), result, expected);
}

fn test_without_a_star() {
    check("c.t", "cut", true);
    check("c.t", "cart", false);
}

fn test_how_often() {
    check("go*al", "gal", true);
    check("go*al", "goal", true);
    check("go*al", "gooooal", true);
    check("go*al", "geal", false);
}

fn test_everything() {
    check(".*", "anything", true);
    check(".*", "", true);
}

fn test_the_star_must_not_stop_too_early() {
    check("a.*b", "abcb", true);
    check("a*a", "aaa", true);
    check("a*a", "", false);
}

fn test_several_stars() {
    check("a*b*c*", "aabbc", true);
    check("a*b*c*", "aabcb", false);
    check(".*a.*", "banana", true);
    check(".*a.*", "lemon", false);
}

fn main() {
    run_tests![
        test_without_a_star,
        test_how_often,
        test_everything,
        test_the_star_must_not_stop_too_early,
        test_several_stars,
    ];
}
