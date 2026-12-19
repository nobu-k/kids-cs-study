fn test_six() {
    check_equal("sum_up_to(6)", sum_up_to(6), 21);
}

fn test_an_odd_number() {
    check_equal("sum_up_to(5)", sum_up_to(5), 15);
}

fn test_one() {
    check_equal("sum_up_to(1)", sum_up_to(1), 1);
}

fn test_zero() {
    check_equal("sum_up_to(0)", sum_up_to(0), 0);
}

fn test_the_exercise_of_gauss() {
    check_equal("sum_up_to(100)", sum_up_to(100), 5050);
}

fn test_a_number_with_18_digits() {
    let n = 123_456_789_012_345_678;
    check_equal(
        &format!("sum_up_to({n})"),
        sum_up_to(n),
        7_620_789_376_619_418_325_712_544_388_812_681,
    );
}

fn main() {
    run_tests![
        test_six,
        test_an_odd_number,
        test_one,
        test_zero,
        test_the_exercise_of_gauss,
        test_a_number_with_18_digits,
    ];
}
