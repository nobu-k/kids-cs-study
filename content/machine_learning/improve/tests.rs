fn test_learn_a_line() {
    let numbers = random_numbers(40, 1000, 8);
    let point = |i: usize| {
        let x = i as f64 / 20.0;
        (x, 1.2 * x - 0.4 + numbers[i + 20] as f64 / 2500.0)
    };
    let points: Vec<(f64, f64)> = (0..20).map(point).collect();
    let (mut a, mut b) = (-1.0, 1.0);
    for step in 0..=120 {
        if step % 6 == 0 {
            let mut rows = vec![vec!['.'; 60]; 40];
            for column in 0..60 {
                let y = (1.0 - a * column as f64 / 60.0 - b) * 40.0;
                if (0.0..40.0).contains(&y) {
                    rows[y as usize][column] = 'o';
                }
            }
            for (x, y) in &points {
                rows[((1.0 - y) * 40.0).clamp(0.0, 39.0) as usize][(x * 60.0) as usize] = 'b';
            }
            let rows: Vec<String> = rows.into_iter().map(String::from_iter).collect();
            let error = mean_error(&points, a, b);
            show_picture(
                &format!("After {step} steps, the error is {error:.4}"),
                &rows,
            );
        }
        (a, b) = improve(&points, a, b, 0.3);
    }
    let what = "Is the error less than 0.02 at the end?";
    check_equal(what, mean_error(&points, a, b) < 0.02, true);
}

#[track_caller]
fn check(points: &[(f64, f64)], a: f64, b: f64, expected: (f64, f64)) {
    let result = improve(points, a, b, 0.1);
    let what = format!("improve(&{points:?}, {a:?}, {b:?}, 0.1)");
    check_close(&format!("the new a of {what}"), result.0, expected.0);
    check_close(&format!("the new b of {what}"), result.1, expected.1);
}

fn test_one_step() {
    check(&[(1.0, 4.0), (2.0, 2.0)], 2.0, 1.0, (1.5, 0.8));
}

fn test_at_the_lowest_place() {
    check(&[(0.0, 1.0), (1.0, 3.0)], 2.0, 1.0, (2.0, 1.0));
}

fn main() {
    run_tests![test_learn_a_line, test_one_step, test_at_the_lowest_place];
}
