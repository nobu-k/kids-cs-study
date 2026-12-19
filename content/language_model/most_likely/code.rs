/// Returns the most frequent word.
fn most_likely<'a>(followers: &BTreeMap<&'a str, usize>) -> &'a str {
    //: begin
    // The words of a BTreeMap are in alphabetical order, and min_by_key returns the first one.
    let best = followers
        .iter()
        .min_by_key(|(_, count)| std::cmp::Reverse(**count));
    best.unwrap().0
    //: end
}
