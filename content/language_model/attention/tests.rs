#[track_caller]
fn check(question: &[f64], keys: &[Vec<f64>], values: &[f64], expected: f64) {
    let result = attention(question, keys, values);
    let what = format!("attention(&{question:?}, &{keys:?}, &{values:?})");
    check_close(&what, (result * 1000.0).round() / 1000.0, expected);
}

fn test_one_key_fits_best() {
    let keys = [vec![1.0, 0.0], vec![0.0, 1.0], vec![0.0, 0.0]];
    check(&[3.0, 0.0], &keys, &[10.0, 20.0, 30.0], 11.358);
}

fn test_a_very_clear_question() {
    check(
        &[100.0, 0.0],
        &[vec![0.0, 1.0], vec![1.0, 0.0]],
        &[10.0, 20.0],
        20.0,
    );
}

fn test_all_keys_are_equal() {
    check(
        &[1.0, 2.0],
        &[vec![1.0, 1.0], vec![1.0, 1.0]],
        &[10.0, 20.0],
        15.0,
    );
}

fn main() {
    run_tests![
        test_one_key_fits_best,
        test_a_very_clear_question,
        test_all_keys_are_equal,
    ];
}
