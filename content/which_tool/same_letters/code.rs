/// Returns groups of the words that consist of the same letters.
fn same_letters<'a>(words: &[&'a str]) -> Vec<Vec<&'a str>> {
    //: begin
    let mut groups: Vec<Vec<&str>> = Vec::new();
    // The position of the group for each key.
    let mut positions: HashMap<Vec<char>, usize> = HashMap::new();
    for &word in words {
        let mut key: Vec<char> = word.chars().collect();
        key.sort_unstable();
        let position = *positions.entry(key).or_insert(groups.len());
        if position == groups.len() {
            groups.push(Vec::new());
        }
        groups[position].push(word);
    }
    groups
    //: end
}
