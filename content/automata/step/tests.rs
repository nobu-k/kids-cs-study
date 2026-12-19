fn flip() -> Rules {
    HashMap::from([(('a', '0'), ('1', 1, 'a')), (('a', '1'), ('0', 1, 'a'))])
}

fn test_one_step() {
    let mut machine = Machine::new('a', "101");
    check_equal(
        "step(&mut machine, &rules)",
        step(&mut machine, &flip()),
        true,
    );
    let expected = HashMap::from([(0, '0'), (1, '0'), (2, '1')]);
    check_equal("the tape", machine.tape, expected);
    check_equal("the position", machine.position, 1);
}

fn test_until_it_stops() {
    let mut machine = Machine::new('a', "101");
    for _ in 0..3 {
        step(&mut machine, &flip());
    }
    let result = step(&mut machine, &flip());
    check_equal("step(&mut machine, &rules) at the end", result, false);
    let tape: String = (0..3).map(|i| machine.tape[&i]).collect();
    check_equal("the tape", tape.as_str(), "010");
}

fn test_to_the_left_of_the_text() {
    let mut machine = Machine::new('a', "1");
    let rules = HashMap::from([(('a', '1'), ('1', -1, 'b')), (('b', '_'), ('7', 1, 'c'))]);
    step(&mut machine, &rules);
    check_equal("the state", machine.state, 'b');
    check_equal("the position", machine.position, -1);
    let result = step(&mut machine, &rules);
    check_equal("step(&mut machine, &rules) on an empty cell", result, true);
    check_equal(
        "the tape",
        machine.tape,
        HashMap::from([(0, '1'), (-1, '7')]),
    );
}

fn main() {
    run_tests![
        test_one_step,
        test_until_it_stops,
        test_to_the_left_of_the_text,
    ];
}
