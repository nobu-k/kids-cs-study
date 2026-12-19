/// For each word, how often each other word follows it.
type Counts<'a> = BTreeMap<&'a str, BTreeMap<&'a str, usize>>;

/// Returns how often each word follows each other word.
fn count_followers<'a>(words: &[&'a str]) -> Counts<'a> {
    //: begin
    let mut counts = Counts::new();
    for pair in words.windows(2) {
        let followers = counts.entry(pair[0]).or_default();
        *followers.entry(pair[1]).or_insert(0) += 1;
    }
    counts
    //: end
}
