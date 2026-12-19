#[track_caller]
fn check(text: Text, expected: &[i64]) {
    check_equal(&format!("run({text:?})"), run(text), expected.to_vec());
}

fn test_count_down() {
    check("x = 3  while x > 0 { print x  x = x - 1 }", &[3, 2, 1]);
}

fn test_the_body_never_runs() {
    check("while 1 > 2 { print 1 }  print 2", &[2]);
}

fn test_a_loop_in_a_loop() {
    let text =
        "a = 1  while a < 4 { b = 1  while b < a + 1 { print a * b  b = b + 1 }  a = a + 1 }";
    check(text, &[1, 2, 4, 3, 6, 9]);
}

fn main() {
    run_tests![
        test_count_down,
        test_the_body_never_runs,
        test_a_loop_in_a_loop,
    ];
}
