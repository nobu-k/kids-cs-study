#[track_caller]
fn check(table: &Table, name: &str, descending: bool, expected: Table) {
    let what = format!("sort_rows(&{table:?}, {name:?}, {descending:?})");
    check_equal(&what, sort_rows(table, name, descending), expected);
}

fn test_by_the_year() {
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
        false,
        table(
            &["title", "author_id", "year"],
            vec![
                vec![text("Emma"), Number(1), Number(1815)],
                vec![text("Persuasion"), Number(1), Number(1817)],
                vec![text("Botchan"), Number(3), Number(1906)],
                vec![text("Kokoro"), Number(3), Number(1914)],
            ],
        ),
    );
}

fn test_the_newest_first() {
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
        true,
        table(
            &["title", "author_id", "year"],
            vec![
                vec![text("Kokoro"), Number(3), Number(1914)],
                vec![text("Botchan"), Number(3), Number(1906)],
                vec![text("Persuasion"), Number(1), Number(1817)],
                vec![text("Emma"), Number(1), Number(1815)],
            ],
        ),
    );
}

fn test_by_a_text() {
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
        false,
        table(
            &["title", "author_id", "year"],
            vec![
                vec![text("Botchan"), Number(3), Number(1906)],
                vec![text("Emma"), Number(1), Number(1815)],
                vec![text("Kokoro"), Number(3), Number(1914)],
                vec![text("Persuasion"), Number(1), Number(1817)],
            ],
        ),
    );
}

fn test_equal_values_stay_in_order() {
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
        false,
        table(
            &["title", "author_id", "year"],
            vec![
                vec![text("Emma"), Number(1), Number(1815)],
                vec![text("Persuasion"), Number(1), Number(1817)],
                vec![text("Kokoro"), Number(3), Number(1914)],
                vec![text("Botchan"), Number(3), Number(1906)],
            ],
        ),
    );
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
        true,
        table(
            &["title", "author_id", "year"],
            vec![
                vec![text("Kokoro"), Number(3), Number(1914)],
                vec![text("Botchan"), Number(3), Number(1906)],
                vec![text("Emma"), Number(1), Number(1815)],
                vec![text("Persuasion"), Number(1), Number(1817)],
            ],
        ),
    );
}

fn main() {
    run_tests![
        test_by_the_year,
        test_the_newest_first,
        test_by_a_text,
        test_equal_values_stay_in_order,
    ];
}
