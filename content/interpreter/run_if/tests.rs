const PROGRAM: Text = "
if x > 10 {
    print 1
} else {
    print 2
}
print 3
";

#[track_caller]
fn check(text: Text, x: i64, expected: &[i64]) {
    let mut state = state_with(&[("x", x)]);
    run_block(&parse(text), &mut state);
    check_equal(
        &format!("the output with x = {x}"),
        state.output,
        expected.to_vec(),
    );
}

fn test_true() {
    check(PROGRAM, 11, &[1, 3]);
}

fn test_false() {
    check(PROGRAM, 10, &[2, 3]);
}

fn test_without_else() {
    check("if x == 1 { print 7 }", 1, &[7]);
    check("if x == 1 { print 7 }", 2, &[]);
}

fn test_an_if_in_an_if() {
    let text = "if x > 0 { if x > 9 { print 2 } else { print 1 } } else { print 0 }";
    check(text, 12, &[2]);
    check(text, 5, &[1]);
    check(text, 0, &[0]);
}

fn main() {
    run_tests![
        test_true,
        test_false,
        test_without_else,
        test_an_if_in_an_if
    ];
}
