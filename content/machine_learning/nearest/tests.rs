fn example(x: f64, y: f64, label: char) -> Example {
    Example { x, y, label }
}

fn test_a_map_of_all_answers() {
    let examples = clouds(5, 30, 40);
    let caption = "The color of each place is the answer for it";
    show_map(caption, &examples, |x, y| nearest(&examples, x, y));
    let result = nearest(&examples, examples[0].x, examples[0].y);
    check_equal("the answer for the place of a red example", result, 'r');
}

fn test_the_example() {
    let examples = [
        example(0.0, 0.0, 'r'),
        example(1.0, 1.0, 'r'),
        example(4.0, 1.0, 'b'),
    ];
    check_equal(
        "nearest(&examples, 3.0, 1.0)",
        nearest(&examples, 3.0, 1.0),
        'b',
    );
    check_equal(
        "nearest(&examples, 0.0, 2.0)",
        nearest(&examples, 0.0, 2.0),
        'r',
    );
}

fn test_a_diagonal() {
    // The distance to the first one is 5, and to the second one 4.2.
    let examples = [example(5.0, 0.0, 'r'), example(3.0, 3.0, 'b')];
    check_equal(
        "nearest(&examples, 0.0, 0.0)",
        nearest(&examples, 0.0, 0.0),
        'b',
    );
}

fn main() {
    run_tests![test_a_map_of_all_answers, test_the_example, test_a_diagonal];
}
