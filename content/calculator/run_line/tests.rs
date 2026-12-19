fn variables_of(pairs: &[(&str, f64)]) -> HashMap<String, f64> {
    pairs
        .iter()
        .map(|(name, value)| (name.to_string(), *value))
        .collect()
}

#[track_caller]
fn check(line: &str, variables: &[(&str, f64)], expected: f64) {
    let what = format!("run_line({line:?}) with {variables:?}");
    check_equal(
        &what,
        run_line(line, &mut variables_of(variables)),
        Ok(expected),
    );
}

fn test_a_calculation() {
    check("2 * (3 + 4)", &[], 14.0);
    check("10 - 4 / 2 - 3", &[], 5.0);
}

fn test_using_a_variable() {
    check("x * x", &[("x", 5.0)], 25.0);
}

fn test_storing_a_variable() {
    let mut variables = HashMap::new();
    check_equal(
        "run_line(\"x = 2 + 3\")",
        run_line("x = 2 + 3", &mut variables),
        Ok(5.0),
    );
    check_equal(
        "the variables after that",
        variables,
        variables_of(&[("x", 5.0)]),
    );
}

fn test_changing_a_variable() {
    let mut variables = variables_of(&[("x", 5.0)]);
    run_line("x = x + 1", &mut variables).unwrap();
    check_equal(
        "the variables after \"x = x + 1\"",
        variables,
        variables_of(&[("x", 6.0)]),
    );
}

fn test_a_small_program() {
    let mut variables = HashMap::new();
    for line in ["width = 4", "height = 2.5", "area = width * height"] {
        run_line(line, &mut variables).unwrap();
    }
    let expected = variables_of(&[("width", 4.0), ("height", 2.5), ("area", 10.0)]);
    check_equal("the variables", variables, expected);
}

fn test_mistakes() {
    for line in ["2 + 3 4", "2 +", "(1 + 2", "1 + 2)", "y + 1", ""] {
        let is_mistake = run_line(line, &mut HashMap::new()).is_err();
        check_equal(
            &format!("run_line({line:?}) returns an error"),
            is_mistake,
            true,
        );
    }
}

fn test_a_mistake_does_not_change_the_variables() {
    let mut variables = variables_of(&[("x", 5.0)]);
    let is_mistake = run_line("x = y", &mut variables).is_err();
    check_equal("run_line(\"x = y\") returns an error", is_mistake, true);
    check_equal(
        "the variables after that",
        variables,
        variables_of(&[("x", 5.0)]),
    );
}

fn main() {
    run_tests![
        test_a_calculation,
        test_using_a_variable,
        test_storing_a_variable,
        test_changing_a_variable,
        test_a_small_program,
        test_mistakes,
        test_a_mistake_does_not_change_the_variables,
    ];
}
