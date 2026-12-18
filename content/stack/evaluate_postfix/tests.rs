#[track_caller]
fn check(expression: &str, expected: i64) {
    let what = format!("the value of {expression}");
    check_equal(&what, evaluate_postfix(&words(expression)), expected);
}

fn test_one_number() {
    check("42", 42);
}

fn test_one_operator() {
    check("3 4 +", 7);
    check("3 4 *", 12);
}

fn test_order_of_the_operands() {
    check("9 4 -", 5);
    check("4 9 -", -5);
}

fn test_several_operators() {
    check("3 4 + 2 *", 14);
    check("3 4 2 * +", 11);
    check("10 2 3 * - 4 -", 0);
}

fn test_deep_stack() {
    check("1 2 3 4 5 + + + +", 15);
}

fn main() {
    run_tests![
        test_one_number,
        test_one_operator,
        test_order_of_the_operands,
        test_several_operators,
        test_deep_stack,
    ];
}
