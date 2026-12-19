#[track_caller]
fn check(base: i64, n: u32) {
    let text = format!("{} print power({base}, {n})", power_program());
    let output = run(text.leak());
    let what = format!("the output of: print power({base}, {n})");
    check_equal(&what, output, vec![base.pow(n)]);
}

fn test_small_powers() {
    check(2, 10);
    check(3, 4);
    check(10, 3);
}

fn test_zero_and_one() {
    check(5, 0);
    check(5, 1);
}

fn test_a_large_power() {
    check(2, 62);
}

fn main() {
    run_tests![test_small_powers, test_zero_and_one, test_a_large_power];
}
