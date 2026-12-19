#[track_caller]
fn check(expression: Box<Expression>, variables: &[(&str, f64)], expected: Result<f64, String>) {
    let what = format!("evaluate of {} with {variables:?}", describe(&expression));
    let variables = variables
        .iter()
        .map(|(name, value)| (name.to_string(), *value))
        .collect();
    check_equal(&what, evaluate(&expression, &variables), expected);
}

fn test_a_number() {
    check(number(12.0), &[], Ok(12.0));
}

fn test_a_name() {
    check(name("x"), &[("x", 5.0)], Ok(5.0));
}

fn test_each_operator() {
    check(operation(number(8.0), '+', number(2.0)), &[], Ok(10.0));
    check(operation(number(8.0), '-', number(2.0)), &[], Ok(6.0));
    check(operation(number(8.0), '*', number(2.0)), &[], Ok(16.0));
    check(operation(number(8.0), '/', number(2.0)), &[], Ok(4.0));
}

fn test_an_operation_on_the_right_side() {
    let right = operation(number(3.0), '+', number(4.0));
    check(operation(number(2.0), '*', right), &[], Ok(14.0));
}

fn test_an_operation_on_the_left_side() {
    let left = operation(number(2.0), '*', number(3.0));
    check(operation(left, '+', number(4.0)), &[], Ok(10.0));
}

fn test_names_in_an_operation() {
    let right = operation(name("b"), '/', number(4.0));
    check(
        operation(name("a"), '-', right),
        &[("a", 10.0), ("b", 8.0)],
        Ok(8.0),
    );
}

fn test_an_unknown_name() {
    let expected = Err("unknown name y".to_owned());
    check(operation(number(1.0), '+', name("y")), &[], expected);
}

fn main() {
    run_tests![
        test_a_number,
        test_a_name,
        test_each_operator,
        test_an_operation_on_the_right_side,
        test_an_operation_on_the_left_side,
        test_names_in_an_operation,
        test_an_unknown_name,
    ];
}
