const COUNT_DOWN: [&str; 9] = [
    "again:",
    "load 0",
    "jump_if_zero end",
    "print",
    "subtract 1",
    "store 0",
    "jump again",
    "end:",
    "stop",
];

fn test_without_labels() {
    let result = assemble(&["set 7", "print", "stop"]);
    let expected = vec![("set", 7), ("print", 0), ("stop", 0)];
    check_equal(
        "assemble(&[\"set 7\", \"print\", \"stop\"])",
        result,
        expected,
    );
}

fn test_with_labels() {
    let expected = vec![
        ("load", 0),
        ("jump_if_zero", 6),
        ("print", 0),
        ("subtract", 1),
        ("store", 0),
        ("jump", 0),
        ("stop", 0),
    ];
    check_equal("assemble(&COUNT_DOWN)", assemble(&COUNT_DOWN), expected);
}

fn test_run_it() {
    let mut c = computer_with(&[5, 1], 0, 0);
    let stopped = c.run(&assemble(&COUNT_DOWN), 1000);
    check_equal("the program stops", stopped, true);
    check_equal("the output", c.output, vec![5, 4, 3, 2, 1]);
}

fn main() {
    run_tests![test_without_labels, test_with_labels, test_run_it];
}
