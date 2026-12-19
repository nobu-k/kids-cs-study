const COUNT_DOWN: [Instruction; 7] = [
    ("load", 0),
    ("jump_if_zero", 6),
    ("print", 0),
    ("subtract", 1),
    ("store", 0),
    ("jump", 1),
    ("stop", 0),
];

fn test_count_down() {
    let mut c = computer_with(&[4, 1], 0, 0);
    check_equal("run(&COUNT_DOWN, 1000)", c.run(&COUNT_DOWN, 1000), true);
    check_equal("the output", c.output, vec![4, 3, 2, 1]);
}

fn test_an_endless_loop() {
    let program = [("set", 1), ("jump", 0)];
    let result = computer_with(&[0], 0, 0).run(&program, 1000);
    check_equal("run of an endless loop", result, false);
}

fn test_the_limit() {
    let program = [("set", 1), ("print", 0), ("stop", 0)];
    let result = computer_with(&[], 0, 0).run(&program, 3);
    check_equal("run of 3 instructions with the limit 3", result, true);
    let result = computer_with(&[], 0, 0).run(&program, 2);
    check_equal("run of 3 instructions with the limit 2", result, false);
}

fn main() {
    run_tests![test_count_down, test_an_endless_loop, test_the_limit];
}
