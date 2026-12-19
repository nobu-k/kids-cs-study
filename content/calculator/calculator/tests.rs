const PROGRAM: &str = "price = 20
count = 3
total = price * count
total - total * 0.1
(price + 5) * count
price +
";

fn test_a_program() {
    // You can write your own program into the standard input.
    let mut program = std::io::read_to_string(std::io::stdin()).unwrap();
    if program.is_empty() {
        program = PROGRAM.to_owned();
    }
    let lines: Vec<&str> = program
        .lines()
        .filter(|line| !line.trim().is_empty())
        .collect();
    let results = run_program(&lines);
    for (line, result) in lines.iter().zip(&results) {
        println!("      {line:<24} {result}");
    }
    check_equal("the number of results", results.len(), lines.len());
}

fn test_lines_use_earlier_results() {
    let results = run_program(&["a = 2", "b = a * 4", "a + b"]);
    let expected = vec!["2".to_owned(), "8".to_owned(), "10".to_owned()];
    check_equal(
        "run_program(&[\"a = 2\", \"b = a * 4\", \"a + b\"])",
        results,
        expected,
    );
}

fn test_go_on_after_a_mistake() {
    let results = run_program(&["a = 5", "a +", "x", "a * 2"]);
    check_equal(
        "the first result",
        results.first().map(String::as_str),
        Some("5"),
    );
    check_equal(
        "the last result",
        results.last().map(String::as_str),
        Some("10"),
    );
    for result in &results[1..3] {
        let what = format!("Does {result:?} begin with \"mistake: \"?");
        check_equal(&what, result.starts_with("mistake: "), true);
    }
}

fn test_nothing_to_run() {
    check_equal("run_program(&[])", run_program(&[]), Vec::new());
}

fn main() {
    run_tests![
        test_a_program,
        test_lines_use_earlier_results,
        test_go_on_after_a_mistake,
        test_nothing_to_run,
    ];
}
