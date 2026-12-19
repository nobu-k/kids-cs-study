fn test_a_picture_of_the_schedule() {
    let schedule = round_robin(&[9, 3, 14, 6], 3);
    let rows: Vec<String> = (0..4)
        .map(|row| {
            let cells = schedule.iter();
            let cell = |&program: &usize| {
                if program == row {
                    ['r', 'g', 'b', 'o'][row]
                } else {
                    '.'
                }
            };
            cells.map(cell).collect()
        })
        .collect();
    show_picture(
        "Time goes from the left to the right. Each program has a row.",
        &rows,
    );
    check_equal("the length of the schedule", schedule.len(), 32);
}

fn test_the_example() {
    let expected = vec![0, 0, 1, 2, 2, 0, 0, 0];
    check_equal(
        "round_robin(&[5, 1, 2], 2)",
        round_robin(&[5, 1, 2], 2),
        expected,
    );
}

fn test_a_long_slice() {
    let expected = vec![0, 0, 0, 1, 1];
    check_equal("round_robin(&[3, 2], 9)", round_robin(&[3, 2], 9), expected);
}

fn test_one_unit_each() {
    let expected = vec![0, 1, 0, 1, 0];
    check_equal("round_robin(&[3, 2], 1)", round_robin(&[3, 2], 1), expected);
}

fn main() {
    run_tests![
        test_a_picture_of_the_schedule,
        test_the_example,
        test_a_long_slice,
        test_one_unit_each,
    ];
}
