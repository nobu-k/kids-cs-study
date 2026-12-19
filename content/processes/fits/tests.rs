#[track_caller]
fn check(pattern: &str, name: &str, expected: bool) {
    let what = format!("fits({pattern:?}, {name:?})");
    check_equal(&what, fits(pattern, name), expected);
}

fn test_all_text_files() {
    check("*.txt", "notes.txt", true);
    check("*.txt", "photo.png", false);
}

fn test_a_star_at_the_end() {
    check("photo*", "photo.png", true);
    check("photo*", "my photo.png", false);
}

fn test_a_star_in_the_middle() {
    check("a*z", "abcz", true);
    check("a*z", "az", true);
    check("a*z", "a", false);
}

fn test_no_overlap() {
    check("aba*aba", "ababa", false);
}

fn test_no_star() {
    check("a.txt", "a.txt", true);
    check("a.txt", "ba.txt", false);
}

fn test_everything() {
    check("*", "x", true);
}

fn main() {
    run_tests![
        test_all_text_files,
        test_a_star_at_the_end,
        test_a_star_in_the_middle,
        test_no_overlap,
        test_no_star,
        test_everything,
    ];
}
