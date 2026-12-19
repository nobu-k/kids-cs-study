#[track_caller]
fn check(line: &str, lines: &[Line], expected: Vec<Line>) {
    let what = format!("run_pipeline({line:?}, &{lines:?})");
    check_equal(&what, run_pipeline(line, lines), expected);
}

fn test_one_command() {
    check("sort", &["b", "a"], vec!["a", "b"]);
}

fn test_different_lines_sorted() {
    check("sort | uniq", &["b", "a", "b", "a"], vec!["a", "b"]);
}

fn test_the_order_matters() {
    check(
        "uniq | sort",
        &["b", "a", "b", "a"],
        vec!["a", "a", "b", "b"],
    );
}

fn test_four_programs() {
    check(
        "grep GET | sort | uniq | head 2",
        &[
            "GET /news",
            "PUT /cat",
            "GET /about",
            "GET /news",
            "GET /zoo",
        ],
        vec!["GET /about", "GET /news"],
    );
}

fn main() {
    run_tests![
        test_one_command,
        test_different_lines_sorted,
        test_the_order_matters,
        test_four_programs,
    ];
}
