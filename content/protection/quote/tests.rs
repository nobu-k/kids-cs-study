#[track_caller]
fn check(text: &str, expected: String) {
    let what = format!("quote({text:?})");
    check_equal(&what, quote(text), expected);
}

fn test_a_harmless_name() {
    check("Ana", "'Ana'".to_string());
}

fn test_an_attack() {
    check("x' OR '1' = '1", "'x'' OR ''1'' = ''1'".to_string());
}

fn test_an_honest_name() {
    check("O'Brien", "'O''Brien'".to_string());
}

fn test_only_a_mark() {
    check("'", "''''".to_string());
    check("", "''".to_string());
}

fn main() {
    run_tests![
        test_a_harmless_name,
        test_an_attack,
        test_an_honest_name,
        test_only_a_mark,
    ];
}
