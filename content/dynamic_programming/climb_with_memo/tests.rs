#[track_caller]
fn check(steps: usize, expected: u64) {
    check_equal(
        &format!("climb_with_memo({steps}, &mut HashMap::new())"),
        climb_with_memo(steps, &mut HashMap::new()),
        expected,
    );
}

fn test_the_smallest_staircases() {
    check(0, 1);
    check(1, 1);
    check(2, 2);
}

fn test_more_steps() {
    check(5, 8);
    check(10, 89);
}

fn test_an_answer_that_is_known() {
    let mut memo = HashMap::from([(3, 3), (4, 5)]);
    check_equal(
        "climb_with_memo(5, &mut {3: 3, 4: 5})",
        climb_with_memo(5, &mut memo),
        8,
    );
}

fn test_90_steps() {
    check_finishes(
        "steps",
        &[28, 31, 34, 37, 90],
        |steps| climb_with_memo(steps, &mut HashMap::new()),
        4_660_046_610_375_530_309,
    );
}

fn main() {
    run_tests![
        test_the_smallest_staircases,
        test_more_steps,
        test_an_answer_that_is_known,
        test_90_steps,
    ];
}
