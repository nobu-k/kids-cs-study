#[track_caller]
fn check(text: Text, expected: i64) {
    let mut state = state_with(&[("x", 5), ("y", 2)]);
    let result = evaluate(&parse_one(text), &mut state);
    let what = text.trim_start_matches("print ");
    check_equal(
        &format!("the value of {what} with x = 5 and y = 2"),
        result,
        expected,
    );
}

fn test_a_number() {
    check("print 12", 12);
}

fn test_a_variable() {
    check("print x", 5);
}

fn test_an_operation() {
    check("print x + 1", 6);
    check("print y * 10", 20);
}

fn test_a_larger_tree() {
    check("print (x - y) * (x + y)", 21);
    check("print x * x - y * y", 21);
}

fn test_a_comparison() {
    check("print x > y", 1);
    check("print x + 1 < y", 0);
}

fn main() {
    run_tests![
        test_a_number,
        test_a_variable,
        test_an_operation,
        test_a_larger_tree,
        test_a_comparison,
    ];
}
