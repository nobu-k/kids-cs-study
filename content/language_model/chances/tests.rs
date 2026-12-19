fn test_a_film_of_the_temperature() {
    for temperature in [0.2, 0.4, 0.7, 1.0, 1.5, 2.0, 3.0, 5.0, 10.0, 50.0] {
        let mut rows = vec![vec!['.'; 34]; 31];
        let result = chances(&[2.0, 1.5, 1.0, 0.5, 0.0], temperature);
        for (i, chance) in result.iter().enumerate() {
            for y in 0..=(30.0 * chance).round() as usize {
                for x in 0..5 {
                    rows[30 - y][7 * i + x] = ['r', 'g', 'b', 'y', 'o'][i];
                }
            }
        }
        let rows: Vec<String> = rows.into_iter().map(String::from_iter).collect();
        let caption = format!("The chances of five words at the temperature {temperature}");
        show_picture(&caption, &rows);
    }
    let sum = chances(&[2.0, 1.5, 1.0, 0.5, 0.0], 1.0).iter().sum();
    check_close("the sum of all chances", sum, 1.0);
}

#[track_caller]
fn check(scores: &[f64], temperature: f64, percent: &[f64]) {
    let result = chances(scores, temperature);
    let result: Vec<f64> = result
        .iter()
        .map(|chance| (100.0 * chance).round())
        .collect();
    let what = format!("chances(&{scores:?}, {temperature:?}) in percent");
    check_equal(&what, result, percent.to_vec());
}

fn test_equal_scores() {
    check(&[3.0, 3.0], 1.0, &[50.0, 50.0]);
}

fn test_the_example() {
    check(&[2.0, 1.0, 0.0], 1.0, &[67.0, 24.0, 9.0]);
    check(&[2.0, 1.0, 0.0], 5.0, &[40.0, 33.0, 27.0]);
}

fn main() {
    run_tests![
        test_a_film_of_the_temperature,
        test_equal_scores,
        test_the_example,
    ];
}
