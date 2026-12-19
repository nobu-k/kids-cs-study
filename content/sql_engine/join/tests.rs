#[track_caller]
fn check(left: &Table, right: &Table, left_name: &str, right_name: &str, expected: Table) {
    let what = format!("join(&{left:?}, &{right:?}, {left_name:?}, {right_name:?})");
    check_equal(&what, join(left, right, left_name, right_name), expected);
}

fn test_books_and_authors() {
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
        &table(
            &["id", "name"],
            vec![
                vec![Number(1), text("Austen")],
                vec![Number(2), text("Verne")],
                vec![Number(3), text("Soseki")],
            ],
        ),
        "author_id",
        "id",
        table(
            &["title", "author_id", "year", "id", "name"],
            vec![
                vec![
                    text("Emma"),
                    Number(1),
                    Number(1815),
                    Number(1),
                    text("Austen"),
                ],
                vec![
                    text("Kokoro"),
                    Number(3),
                    Number(1914),
                    Number(3),
                    text("Soseki"),
                ],
                vec![
                    text("Persuasion"),
                    Number(1),
                    Number(1817),
                    Number(1),
                    text("Austen"),
                ],
                vec![
                    text("Botchan"),
                    Number(3),
                    Number(1906),
                    Number(3),
                    text("Soseki"),
                ],
            ],
        ),
    );
}

fn test_authors_first() {
    check(
        &table(
            &["id", "name"],
            vec![
                vec![Number(1), text("Austen")],
                vec![Number(2), text("Verne")],
                vec![Number(3), text("Soseki")],
            ],
        ),
        &table(
            &["title", "author_id", "year"],
            vec![
                vec![text("Emma"), Number(1), Number(1815)],
                vec![text("Kokoro"), Number(3), Number(1914)],
                vec![text("Persuasion"), Number(1), Number(1817)],
                vec![text("Botchan"), Number(3), Number(1906)],
            ],
        ),
        "id",
        "author_id",
        table(
            &["id", "name", "title", "author_id", "year"],
            vec![
                vec![
                    Number(1),
                    text("Austen"),
                    text("Emma"),
                    Number(1),
                    Number(1815),
                ],
                vec![
                    Number(1),
                    text("Austen"),
                    text("Persuasion"),
                    Number(1),
                    Number(1817),
                ],
                vec![
                    Number(3),
                    text("Soseki"),
                    text("Kokoro"),
                    Number(3),
                    Number(1914),
                ],
                vec![
                    Number(3),
                    text("Soseki"),
                    text("Botchan"),
                    Number(3),
                    Number(1906),
                ],
            ],
        ),
    );
}

fn test_no_partner() {
    check(
        &table(&["a"], vec![vec![Number(1)]]),
        &table(&["b"], vec![vec![Number(2)]]),
        "a",
        "b",
        table(&["a", "b"], vec![]),
    );
}

fn main() {
    run_tests![test_books_and_authors, test_authors_first, test_no_partner,];
}
