#[track_caller]
fn check(salt: &str, secret: &str, password: &str, expected: bool) {
    let stored = (salt, digest(&[salt, secret].concat()));
    let what = format!("check_password({stored:?}, {password:?})");
    check_equal(&what, check_password(stored, password), expected);
}

fn test_the_right_password() {
    check("x7f", "sesame", "sesame", true);
    check("q2k", "sesame", "sesame", true);
}

fn test_wrong_passwords() {
    check("x7f", "sesame", "Sesame", false);
    check("x7f", "sesame", "", false);
}

fn test_the_salt_matters() {
    let stored = ("q2k", digest("x7fsesame"));
    check_equal(
        "the hash with another salt",
        check_password(stored, "sesame"),
        false,
    );
}

fn main() {
    run_tests![
        test_the_right_password,
        test_wrong_passwords,
        test_the_salt_matters,
    ];
}
