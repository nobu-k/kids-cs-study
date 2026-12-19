use Instruction::{Calculate, Load, Push, Store};

fn test_the_code_for_set() {
    let expected = vec![Load("y"), Push(1), Calculate("+"), Store("x")];
    let code = compile_block(&parse("x = y + 1"));
    check_equal("the code for x = y + 1", code, expected);
}

fn test_the_code_for_print() {
    let expected = vec![Load("x"), Instruction::Print];
    let code = compile_block(&parse("print x"));
    check_equal("the code for print x", code, expected);
}

fn test_run_a_program() {
    check_output(
        compile_block,
        "x = 3 + 4  print x  x = x * 2  print x",
        &[],
        &[7, 14],
    );
}

fn test_swap_two_variables() {
    let text = "old = a  a = b  b = old  print a  print b";
    check_output(compile_block, text, &[("a", 1), ("b", 2)], &[2, 1]);
}

fn main() {
    run_tests![
        test_the_code_for_set,
        test_the_code_for_print,
        test_run_a_program,
        test_swap_two_variables,
    ];
}
