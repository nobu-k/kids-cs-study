#[track_caller]
fn check(text: Text, expected: &[i64]) {
    check_equal(&format!("run({text:?})"), run(text), expected.to_vec());
}

fn test_print() {
    check("print 3 + 4", &[7]);
}

fn test_variables() {
    check("x = 3  print x  print x * x", &[3, 9]);
}

fn test_change_a_variable() {
    check("x = 3  x = x + 1  print x", &[4]);
}

fn test_swap_two_variables() {
    let text = "a = 1  b = 2  old = a  a = b  b = old  print a  print b";
    check(text, &[2, 1]);
}

fn main() {
    run_tests![
        test_print,
        test_variables,
        test_change_a_variable,
        test_swap_two_variables,
    ];
}
