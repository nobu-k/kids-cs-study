#[track_caller]
fn check(value: i64, position: usize, name: &str, number: usize, expected: usize) {
    let c = computer_with(&[0], value, position);
    let what = format!(
        "next_position({name:?}, {number}) at position {position} with {value} in the register"
    );
    check_equal(&what, c.next_position(name, number), expected);
}

fn test_other_instructions() {
    check(0, 4, "add", 0, 5);
    check(0, 0, "set", 7, 1);
}

fn test_jump() {
    check(3, 4, "jump", 1, 1);
    check(0, 4, "jump", 9, 9);
}

fn test_jump_if_zero() {
    check(0, 4, "jump_if_zero", 9, 9);
    check(3, 4, "jump_if_zero", 9, 5);
    check(-1, 4, "jump_if_zero", 9, 5);
}

fn main() {
    run_tests![test_other_instructions, test_jump, test_jump_if_zero];
}
