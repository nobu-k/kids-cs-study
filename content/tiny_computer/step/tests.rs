const PROGRAM: [Instruction; 6] = [
    ("load", 0),
    ("add", 1),
    ("store", 2),
    ("jump", 5),
    ("set", 0),
    ("stop", 0),
];

fn test_one_step() {
    let mut c = computer_with(&[3, 4, 0], 0, 0);
    check_equal("step(&program) for load 0", c.step(&PROGRAM), true);
    check_equal("the register", c.value, 3);
    check_equal("the position", c.position, 1);
}

fn test_four_steps() {
    let mut c = computer_with(&[3, 4, 0], 0, 0);
    for _ in 0..4 {
        c.step(&PROGRAM);
    }
    check_equal("the memory after 3 + 4", c.memory, vec![3, 4, 7]);
    check_equal("the position after the jump", c.position, 5);
}

fn test_stop() {
    let mut c = computer_with(&[3, 4, 0], 0, 5);
    check_equal("step(&program) for stop", c.step(&PROGRAM), false);
    check_equal("the position", c.position, 5);
}

fn main() {
    run_tests![test_one_step, test_four_steps, test_stop];
}
