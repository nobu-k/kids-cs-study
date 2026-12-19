#[track_caller]
fn check(table: &Table, name: &str, operator: &str, value: &Value, expected: Table) {
    let what = format!("choose_rows(&{table:?}, {name:?}, {operator:?}, &{value:?})");
    check_equal(&what, choose_rows(table, name, operator, value), expected);
}

fn test_greater() {
    check(
        &table(
            &["title", "author_id", "year"],
            vec![
                vec![text("Emma"), Number(1), Number(1815)],
                vec![text("Kokoro"), Number(3), Number(1914)],
                vec![text("Persuasion"), Number(1), Number(1817)],
                vec![text("Botchan"), Number(3), Number(1906)],
            ],
        ),
        "year",
        ">",
        &Number(1900),
        table(
            &["title", "author_id", "year"],
            vec![
                vec![text("Kokoro"), Number(3), Number(1914)],
                vec![text("Botchan"), Number(3), Number(1906)],
            ],
        ),
    );
}

fn test_smaller() {
    check(
        &table(
            &["title", "author_id", "year"],
            vec![
                vec![text("Emma"), Number(1), Number(1815)],
                vec![text("Kokoro"), Number(3), Number(1914)],
                vec![text("Persuasion"), Number(1), Number(1817)],
                vec![text("Botchan"), Number(3), Number(1906)],
            ],
        ),
        "year",
        "<",
        &Number(1817),
        table(
            &["title", "author_id", "year"],
            vec![vec![text("Emma"), Number(1), Number(1815)]],
        ),
    );
}

fn test_equal() {
    check(
        &table(
            &["title", "author_id", "year"],
            vec![
                vec![text("Emma"), Number(1), Number(1815)],
                vec![text("Kokoro"), Number(3), Number(1914)],
                vec![text("Persuasion"), Number(1), Number(1817)],
                vec![text("Botchan"), Number(3), Number(1906)],
            ],
        ),
        "title",
        "=",
        &text("Emma"),
        table(
            &["title", "author_id", "year"],
            vec![vec![text("Emma"), Number(1), Number(1815)]],
        ),
    );
}

fn test_no_row_fits() {
    check(
        &table(
            &["title", "author_id", "year"],
            vec![
                vec![text("Emma"), Number(1), Number(1815)],
                vec![text("Kokoro"), Number(3), Number(1914)],
                vec![text("Persuasion"), Number(1), Number(1817)],
                vec![text("Botchan"), Number(3), Number(1906)],
            ],
        ),
        "author_id",
        "=",
        &Number(99),
        table(&["title", "author_id", "year"], vec![]),
    );
}

fn main() {
    run_tests![test_greater, test_smaller, test_equal, test_no_row_fits,];
}
