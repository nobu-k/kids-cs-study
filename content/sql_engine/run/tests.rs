#[track_caller]
fn check(query: &str, columns: &[&str], rows: Vec<Vec<Value>>) {
    let books = vec![
        vec![text("Emma"), Number(1), Number(1815)],
        vec![text("Kokoro"), Number(3), Number(1914)],
        vec![text("Persuasion"), Number(1), Number(1817)],
        vec![text("Botchan"), Number(3), Number(1906)],
        vec![text("Five Weeks in a Balloon"), Number(2), Number(1863)],
    ];
    let authors = [(1, "Austen"), (2, "Verne"), (3, "Soseki")];
    let authors = authors.map(|(id, name)| vec![Number(id), text(name)]);
    let database = BTreeMap::from([
        ("book", table(&["title", "author_id", "year"], books)),
        ("author", table(&["id", "name"], authors.to_vec())),
    ]);
    let result = run(query, &database);
    show_table(query, &result);
    check_equal(query, result, table(columns, rows));
}

fn test_one_column() {
    let names = ["Austen", "Verne", "Soseki"];
    check(
        "SELECT name FROM author",
        &["name"],
        names.map(|name| vec![text(name)]).to_vec(),
    );
}

fn test_where() {
    let query = "SELECT title, year FROM book WHERE year > 1910";
    check(
        query,
        &["title", "year"],
        vec![vec![text("Kokoro"), Number(1914)]],
    );
}

fn test_order_and_limit() {
    let query = "SELECT title FROM book ORDER BY year LIMIT 2";
    check(
        query,
        &["title"],
        vec![vec![text("Emma")], vec![text("Persuasion")]],
    );
}

fn test_join() {
    let query = "SELECT title FROM book JOIN author ON author_id = id WHERE name = 'Austen'";
    check(
        query,
        &["title"],
        vec![vec![text("Emma")], vec![text("Persuasion")]],
    );
}

fn test_everything_together() {
    let query = "SELECT name, count FROM book JOIN author ON author_id = id \
                 WHERE year < 1910 GROUP BY name ORDER BY count DESC LIMIT 2";
    let rows = vec![
        vec![text("Austen"), Number(2)],
        vec![text("Soseki"), Number(1)],
    ];
    check(query, &["name", "count"], rows);
}

fn main() {
    run_tests![
        test_one_column,
        test_where,
        test_order_and_limit,
        test_join,
        test_everything_together,
    ];
}
