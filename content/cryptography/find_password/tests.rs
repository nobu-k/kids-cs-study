#[track_caller]
fn check(password: &str, expected: Option<&str>) {
    let words = [
        "123456", "password", "qwerty", "dragon", "letmein", "football", "monkey",
    ];
    let result = find_password(fingerprint(password), &words);
    let what = format!("find_password(the fingerprint of {password:?}, &popular_words)");
    check_equal(&what, result, expected);
}

fn test_a_popular_password() {
    check("dragon", Some("dragon"));
    check("123456", Some("123456"));
    check("monkey", Some("monkey"));
}

fn test_a_good_password() {
    check("correct horse battery staple", None);
    check("Dragon", None);
}

fn main() {
    run_tests![test_a_popular_password, test_a_good_password];
}
