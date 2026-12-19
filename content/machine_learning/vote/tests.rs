fn example(x: f64, y: f64, label: char) -> Example {
    Example { x, y, label }
}

fn test_three_maps() {
    let examples = clouds(5, 30, 40);
    for k in [1, 5, 15] {
        let caption = format!("The {k} nearest neighbors vote");
        show_map(&caption, &examples, |x, y| vote(&examples, x, y, k));
    }
    let result = vote(&examples, 2.0, 2.0, 5);
    check_equal("the answer at the top left with k = 5", result, 'r');
}

fn test_one_against_two() {
    let examples = [
        example(0.0, 0.0, 'r'),
        example(2.0, 0.0, 'b'),
        example(0.0, 3.0, 'b'),
        example(50.0, 50.0, 'r'),
    ];
    check_equal(
        "vote(&examples, 0.0, 0.0, 1)",
        vote(&examples, 0.0, 0.0, 1),
        'r',
    );
    check_equal(
        "vote(&examples, 0.0, 0.0, 3)",
        vote(&examples, 0.0, 0.0, 3),
        'b',
    );
}

fn test_all_examples() {
    let examples = [
        example(0.0, 0.0, 'r'),
        example(9.0, 9.0, 'b'),
        example(8.0, 8.0, 'b'),
        example(7.0, 7.0, 'b'),
        example(1.0, 1.0, 'r'),
    ];
    check_equal(
        "vote(&examples, 0.0, 0.0, 5)",
        vote(&examples, 0.0, 0.0, 5),
        'b',
    );
}

fn main() {
    run_tests![test_three_maps, test_one_against_two, test_all_examples];
}
