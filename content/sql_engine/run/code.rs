/// Does one step of a query, and returns the new table.
fn apply(table: Table, step: &str, words: &[&str], database: &BTreeMap<&str, Table>) -> Table {
    match step {
        "FROM" => database[words[0]].clone(),
        "JOIN" => join(&table, &database[words[0]], words[2], words[4]),
        "WHERE" => choose_rows(&table, words[0], words[1], &read_value(words[2])),
        "GROUP" => count_groups(&table, words[0]),
        "ORDER" => sort_rows(&table, words[0], words.last() == Some(&"DESC")),
        "LIMIT" => {
            let count = words[0].parse().unwrap();
            Table {
                rows: table.rows.into_iter().take(count).collect(),
                ..table
            }
        }
        _ => project(&table, words),
    }
}

/// Returns the result of a query. The database maps names to tables.
fn run(query: &str, database: &BTreeMap<&str, Table>) -> Table {
    let mut table = table(&[], vec![]);
    //: bug
    // TODO: do all steps of the plan
    //: begin
    let clauses = split_clauses(&tokens(query));
    for step in plan(&clauses) {
        table = apply(table, step, &clauses[step], database);
    }
    //: end
    table
}
