#[track_caller]
fn check(text: Text, expected: Text) {
    let what = format!("fold({})", text.trim_start_matches("print "));
    check_equal(&what, fold(parse_one(text)), parse_one(expected));
}

fn test_two_numbers() {
    check("print 60 * 60", "print 3600");
}

fn test_several_levels() {
    check("print (1 + 2) * (3 + 4)", "print 21");
}

fn test_a_part_of_the_tree() {
    check("print x * (60 * 60)", "print x * 3600");
    check("print (1 + 1) * x + 5 * 2", "print 2 * x + 10");
}

fn test_nothing_to_do() {
    check("print x + y", "print x + y");
    check("print 7", "print 7");
}

fn test_fewer_steps() {
    let value = parse_one("print x * (60 * 60) + (10 - 3)");
    let steps = [value.clone(), fold(value)].map(|expression| {
        let body = vec![
            Statement::Set("y", expression),
            Statement::Set("x", parse_one("print x - 1")),
        ];
        let program = vec![Statement::While(parse_one("print x > 0"), body)];
        execute_code(&compile_block(&program), &[("x", 100)]).1
    });
    check_equal("steps of a loop before and after fold", steps, [1904, 1504]);
}

fn main() {
    run_tests![
        test_two_numbers,
        test_several_levels,
        test_a_part_of_the_tree,
        test_nothing_to_do,
        test_fewer_steps,
    ];
}
