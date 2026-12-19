#[track_caller]
fn check(table: &Table, name: &str, expected: Table) {
    let what = format!("count_groups(&{table:?}, {name:?})");
    check_equal(&what, count_groups(table, name), expected);
}

fn test_books_per_author() {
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
        table(
            &["author_id", "count"],
            vec![vec![Number(1), Number(2)], vec![Number(3), Number(2)]],
        ),
    );
}

fn test_every_row_is_a_group() {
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
        table(
            &["year", "count"],
            vec![
                vec![Number(1815), Number(1)],
                vec![Number(1817), Number(1)],
                vec![Number(1906), Number(1)],
                vec![Number(1914), Number(1)],
            ],
        ),
    );
}

fn test_groups_of_texts() {
    check(
        &table(
            &["genre"],
            vec![vec![text("poem")], vec![text("novel")], vec![text("poem")]],
        ),
        "genre",
        table(
            &["genre", "count"],
            vec![
                vec![text("novel"), Number(1)],
                vec![text("poem"), Number(2)],
            ],
        ),
    );
}

fn test_no_rows() {
    check(
        &table(&["genre"], vec![]),
        "genre",
        table(&["genre", "count"], vec![]),
    );
}

fn main() {
    run_tests![
        test_books_per_author,
        test_every_row_is_a_group,
        test_groups_of_texts,
        test_no_rows,
    ];
}
