#[track_caller]
fn check(query: &str, expected: Vec<&str>) {
    let what = format!("tokens({query:?})");
    check_equal(&what, tokens(query), expected);
}

fn test_a_simple_query() {
    check(
        "SELECT title FROM book",
        vec!["SELECT", "title", "FROM", "book"],
    );
}

fn test_commas_and_numbers() {
    check(
        "SELECT title, year FROM book LIMIT 10",
        vec![
            "SELECT", "title", ",", "year", "FROM", "book", "LIMIT", "10",
        ],
    );
}

fn test_no_spaces_around_a_sign() {
    check("WHERE year>1900", vec!["WHERE", "year", ">", "1900"]);
}

fn test_a_text_with_spaces() {
    check(
        "WHERE genre = 'science fiction' LIMIT 3",
        vec!["WHERE", "genre", "=", "'science fiction'", "LIMIT", "3"],
    );
}

fn test_an_empty_query() {
    check("  ", vec![]);
}

fn main() {
    run_tests![
        test_a_simple_query,
        test_commas_and_numbers,
        test_no_spaces_around_a_sign,
        test_a_text_with_spaces,
        test_an_empty_query,
    ];
}
