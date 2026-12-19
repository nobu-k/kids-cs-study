const KEYWORDS: [&str; 7] = ["SELECT", "FROM", "JOIN", "WHERE", "GROUP", "ORDER", "LIMIT"];

/// Returns a map from each keyword to the tokens after it.
fn split_clauses<'a>(tokens: &[&'a str]) -> BTreeMap<&'a str, Vec<&'a str>> {
    let mut clauses: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    let mut keyword = "";
    //: bug
    // TODO: go through the tokens
    //: begin
    for token in tokens {
        if KEYWORDS.contains(token) {
            keyword = token;
            clauses.insert(keyword, Vec::new());
        } else if ![",", "BY"].contains(token) {
            clauses.get_mut(keyword).unwrap().push(token);
        }
    }
    //: end
    clauses
}
