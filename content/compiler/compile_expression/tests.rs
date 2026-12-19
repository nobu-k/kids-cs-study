use Instruction::{Calculate, Load, Push};

#[track_caller]
fn check(text: Text, expected: &[Instruction]) {
    let code = compile_expression(&parse_one(text));
    let what = text.trim_start_matches("print ");
    check_equal(&format!("the code for {what}"), code, expected.to_vec());
}

fn test_a_number_and_a_name() {
    check("print 7", &[Push(7)]);
    check("print x", &[Load("x")]);
}

fn test_an_operation() {
    check("print x - 1", &[Load("x"), Push(1), Calculate("-")]);
}

fn test_the_left_side_is_an_operation() {
    let expected = [Push(2), Push(3), Calculate("+"), Load("x"), Calculate("*")];
    check("print (2 + 3) * x", &expected);
}

fn test_the_right_side_is_an_operation() {
    let expected = [Push(2), Push(3), Load("x"), Calculate("*"), Calculate("+")];
    check("print 2 + 3 * x", &expected);
}

fn main() {
    run_tests![
        test_a_number_and_a_name,
        test_an_operation,
        test_the_left_side_is_an_operation,
        test_the_right_side_is_an_operation,
    ];
}
