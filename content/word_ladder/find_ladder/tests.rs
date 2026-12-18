/// Checks a ladder. There may be several right ones.
#[track_caller]
fn check(start: &str, goal: &str, steps: usize) {
    let what = format!("find_ladder(&words, {start:?}, {goal:?})");
    let Some(ladder) = find_ladder(&words(), start, goal) else {
        panic!("{what} has not found the ladder");
    };
    println!("{}", ladder.join(" "));
    let ends = (ladder[0].as_str(), ladder[ladder.len() - 1].as_str());
    check_equal(&format!("the ends of {what}"), ends, (start, goal));
    for pair in ladder.windows(2) {
        let (a, b) = (&pair[0], &pair[1]);
        let differences = a.chars().zip(b.chars()).filter(|(x, y)| x != y).count();
        if !words().contains(&b.as_str()) || differences != 1 {
            panic!("{what}: the step from {a:?} to {b:?} is not allowed");
        }
    }
    let what = format!("the number of steps of {what}");
    check_equal(&what, ladder.len() - 1, steps);
}

fn test_from_cold_to_warm() {
    check("cold", "warm", 4);
}

fn test_from_time_to_gold() {
    check("time", "gold", 7);
}

fn test_from_nice_to_bark() {
    check("nice", "bark", 13);
}

fn test_only_one_step() {
    let ladder = find_ladder(&["cat", "cot"], "cat", "cot");
    let expected = vec!["cat".to_string(), "cot".to_string()];
    check_equal(
        "find_ladder(&words, \"cat\", \"cot\")",
        ladder,
        Some(expected),
    );
}

fn test_start_and_goal_are_the_same() {
    let ladder = find_ladder(&["cat"], "cat", "cat");
    let expected = vec!["cat".to_string()];
    check_equal(
        "find_ladder(&words, \"cat\", \"cat\")",
        ladder,
        Some(expected),
    );
}

fn test_there_is_no_ladder() {
    let ladder = find_ladder(&words(), "cold", "echo");
    check_equal("find_ladder(&words, \"cold\", \"echo\")", ladder, None);
}

fn main() {
    run_tests![
        test_from_cold_to_warm,
        test_from_time_to_gold,
        test_from_nice_to_bark,
        test_only_one_step,
        test_start_and_goal_are_the_same,
        test_there_is_no_ladder,
    ];
}
