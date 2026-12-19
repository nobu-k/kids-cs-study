#[track_caller]
fn check(table: &Table, names: &[&str], expected: Table) {
    let what = format!("project(&{table:?}, &{names:?})");
    check_equal(&what, project(table, names), expected);
}

fn test_one_column() {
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
        &["title"],
        table(
            &["title"],
            vec![
                vec![text("Emma")],
                vec![text("Kokoro")],
                vec![text("Persuasion")],
                vec![text("Botchan")],
            ],
        ),
    );
}

fn test_another_order() {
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
        &["year", "title"],
        table(
            &["year", "title"],
            vec![
                vec![Number(1815), text("Emma")],
                vec![Number(1914), text("Kokoro")],
                vec![Number(1817), text("Persuasion")],
                vec![Number(1906), text("Botchan")],
            ],
        ),
    );
}

fn test_no_rows() {
    check(&table(&["a", "b"], vec![]), &["b"], table(&["b"], vec![]));
}

fn main() {
    run_tests![test_one_column, test_another_order, test_no_rows,];
}
