#[track_caller]
fn check(file: (u32, &str, &str), user: &str, groups: &[&str], wish: u32, expected: bool) {
    let what = format!("may_access({file:?}, {user:?}, &{groups:?}, {wish:?})");
    check_equal(&what, may_access(file, user, groups, wish), expected);
}

fn test_the_owner() {
    check((416, "ana", "team"), "ana", &[], 4, true);
    check((416, "ana", "team"), "ana", &[], 2, true);
}

fn test_somebody_in_the_group() {
    check((416, "ana", "team"), "ben", &["chess", "team"], 4, true);
    check((416, "ana", "team"), "ben", &["chess", "team"], 2, false);
}

fn test_somebody_else() {
    check((416, "ana", "team"), "cem", &["chess"], 4, false);
}

fn test_the_first_group_that_fits_decides() {
    check((63, "ana", "team"), "ana", &["team"], 4, false);
    check((63, "ana", "team"), "cem", &[], 4, true);
}

fn main() {
    run_tests![
        test_the_owner,
        test_somebody_in_the_group,
        test_somebody_else,
        test_the_first_group_that_fits_decides,
    ];
}
