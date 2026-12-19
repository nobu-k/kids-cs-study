fn test_find_a_border() {
    let examples = clouds(11, 25, 18);
    let inputs = |x: f64, y: f64| [x / 24.0 - 1.0, y / 24.0 - 1.0];
    let (mut weights, mut bias) = (vec![0.5, 0.0], 0.0);
    let answer = |weights: &[f64], bias: f64, x: f64, y: f64| {
        if fires(weights, bias, &inputs(x, y)) == 1 {
            'b'
        } else {
            'r'
        }
    };
    for step in 0..150 {
        if step % 10 == 0 {
            let caption = format!("After {step} examples");
            show_map(&caption, &examples, |x, y| answer(&weights, bias, x, y));
        }
        // Show a red and a blue one in turns.
        let example = examples[step / 2 % 25 + 25 * (step % 2)];
        let target = (example.label == 'b') as u8;
        (weights, bias) = learn(&weights, bias, &inputs(example.x, example.y), target);
    }
    let is_wrong = |one: &&Example| answer(&weights, bias, one.x, one.y) != one.label;
    let wrong = examples.iter().filter(is_wrong).count();
    let what = format!("{wrong} of 50 answers are wrong at the end. Is that at most 2?");
    check_equal(&what, wrong <= 2, true);
}

#[track_caller]
fn check(weights: [f64; 2], target: u8, expected: (Vec<f64>, f64)) {
    let what = format!("learn(&{weights:?}, 0.0, &[1.0, 3.0], {target})");
    check_equal(&what, learn(&weights, 0.0, &[1.0, 3.0], target), expected);
}

fn test_it_should_have_fired() {
    check([1.0, -2.0], 1, (vec![2.0, 1.0], 1.0));
}

fn test_it_was_too_eager() {
    check([1.0, 2.0], 0, (vec![0.0, -1.0], -1.0));
}

fn test_the_answer_was_right() {
    check([1.0, 2.0], 1, (vec![1.0, 2.0], 0.0));
}

fn main() {
    run_tests![
        test_find_a_border,
        test_it_should_have_fired,
        test_it_was_too_eager,
        test_the_answer_was_right,
    ];
}
