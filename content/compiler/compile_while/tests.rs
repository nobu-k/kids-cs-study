use Instruction::{Calculate, Load, Push, Skip, SkipIfZero, Store};

fn test_the_code() {
    let expected = vec![
        Load("x"),
        SkipIfZero(5),
        Load("x"),
        Push(1),
        Calculate("-"),
        Store("x"),
        Skip(-7),
    ];
    let code = compile_block(&parse("while x { x = x - 1 }"));
    check_equal("the code for while x { x = x - 1 }", code, expected);
}

fn test_count_down() {
    let text = "while x > 0 { print x  x = x - 1 }  print 99";
    check_output(compile_block, text, &[("x", 3)], &[3, 2, 1, 99]);
}

fn test_the_body_never_runs() {
    let text = "while x > 0 { print x  x = x - 1 }  print 99";
    check_output(compile_block, text, &[("x", 0)], &[99]);
}

fn test_greatest_common_divisor() {
    let text = "while b > 0 { rest = a % b  a = b  b = rest }  print a";
    check_output(compile_block, text, &[("a", 48), ("b", 18)], &[6]);
}

fn test_a_loop_in_a_loop() {
    let text =
        "a = 1  while a < 4 { b = 1  while b < a + 1 { print a * b  b = b + 1 }  a = a + 1 }";
    check_output(compile_block, text, &[], &[1, 2, 4, 3, 6, 9]);
}

fn main() {
    run_tests![
        test_the_code,
        test_count_down,
        test_the_body_never_runs,
        test_greatest_common_divisor,
        test_a_loop_in_a_loop,
    ];
}
