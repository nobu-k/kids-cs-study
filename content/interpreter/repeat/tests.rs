#[track_caller]
fn check(count: Text, body: Text, expected: &[i64]) {
    let mut state = state_with(&[("x", 2)]);
    run_block(&repeat(parse_one(count), parse(body)), &mut state);
    let count = count.trim_start_matches("print ");
    let what = format!("the output of: repeat {count} {{ {body} }}");
    check_equal(&what, state.output, expected.to_vec());
}

fn test_three_times() {
    check("print 3", "print 7", &[7, 7, 7]);
}

fn test_the_count_is_an_expression() {
    check("print x * 2", "print x", &[2, 2, 2, 2]);
}

fn test_zero_times() {
    check("print 0", "print 7", &[]);
}

fn test_the_body_changes_variables() {
    check("print 5", "x = x * 2  print x", &[4, 8, 16, 32, 64]);
}

fn main() {
    run_tests![
        test_three_times,
        test_the_count_is_an_expression,
        test_zero_times,
        test_the_body_changes_variables,
    ];
}
