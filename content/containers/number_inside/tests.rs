#[track_caller]
fn check(processes: &[(u32, &str)], wanted: u32, expected: usize) {
    let what = format!("number_inside(&{processes:?}, {wanted:?})");
    check_equal(&what, number_inside(processes, wanted), expected);
}

fn test_the_first_ones() {
    check(
        &[(840, "shop"), (841, "blog"), (902, "shop"), (955, "shop")],
        840,
        1,
    );
    check(
        &[(840, "shop"), (841, "blog"), (902, "shop"), (955, "shop")],
        841,
        1,
    );
}

fn test_the_third_one() {
    check(
        &[(840, "shop"), (841, "blog"), (902, "shop"), (955, "shop")],
        955,
        3,
    );
}

fn test_alone() {
    check(&[(7, "x")], 7, 1);
}

fn main() {
    run_tests![test_the_first_ones, test_the_third_one, test_alone,];
}
