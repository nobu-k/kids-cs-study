#[track_caller]
fn check(text: Text, expected: &[i64]) {
    check_equal(&format!("run({text:?})"), run(text), expected.to_vec());
}

fn test_a_call() {
    check(
        "function square(x) { result = x * x }  print square(3)",
        &[9],
    );
}

fn test_two_parameters() {
    let text = "function area(a, b) { result = a * b }  print area(3, 4)";
    check(text, &[12]);
}

fn test_the_variables_outside_do_not_change() {
    let text = "function square(x) { result = x * x }  x = 5  print square(3) + x";
    check(text, &[14]);
}

fn test_a_call_in_a_call() {
    let text = "function square(x) { result = x * x }  print square(square(3))";
    check(text, &[81]);
}

fn test_recursion() {
    let text =
        "function f(n) { if n == 0 { result = 1 } else { result = n * f(n - 1) } }  print f(5)";
    check(text, &[120]);
}

fn main() {
    run_tests![
        test_a_call,
        test_two_parameters,
        test_the_variables_outside_do_not_change,
        test_a_call_in_a_call,
        test_recursion,
    ];
}
