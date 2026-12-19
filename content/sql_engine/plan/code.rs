const ORDER_OF_STEPS: [&str; 7] = ["FROM", "JOIN", "WHERE", "GROUP", "ORDER", "LIMIT", "SELECT"];

/// Returns the keywords of the query in the order of execution.
fn plan(clauses: &BTreeMap<&str, Vec<&str>>) -> Vec<&'static str> {
    //: begin
    let is_there = |step: &&str| clauses.contains_key(step);
    ORDER_OF_STEPS.into_iter().filter(is_there).collect()
    //: end
}
