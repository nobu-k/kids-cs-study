use Instruction::{Load, Push, Skip, SkipIfZero};

fn test_the_code() {
    let print = || Instruction::Print;
    let expected = vec![
        Load("x"),
        SkipIfZero(3),
        Push(1),
        print(),
        Skip(2),
        Push(2),
        print(),
    ];
    let code = compile_block(&parse("if x { print 1 } else { print 2 }"));
    check_equal(
        "the code for if x { print 1 } else { print 2 }",
        code,
        expected,
    );
}

fn test_run_it() {
    let text = "if x > 10 { print 1 } else { print 2 }  print 3";
    check_output(compile_block, text, &[("x", 11)], &[1, 3]);
    check_output(compile_block, text, &[("x", 10)], &[2, 3]);
}

fn test_without_else() {
    check_output(
        compile_block,
        "if x { print 1 }  print 2",
        &[("x", 1)],
        &[1, 2],
    );
    check_output(
        compile_block,
        "if x { print 1 }  print 2",
        &[("x", 0)],
        &[2],
    );
}

fn test_an_if_in_an_if() {
    let text = "if x > 0 { if x > 9 { print 2 } else { print 1 } } else { print 0 }";
    check_output(compile_block, text, &[("x", 12)], &[2]);
    check_output(compile_block, text, &[("x", 5)], &[1]);
    check_output(compile_block, text, &[("x", 0)], &[0]);
}

fn main() {
    run_tests![
        test_the_code,
        test_run_it,
        test_without_else,
        test_an_if_in_an_if,
    ];
}
