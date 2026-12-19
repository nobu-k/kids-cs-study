/// Returns a map from each word to the numbers of its texts.
fn build_index<'a>(texts: &[Vec<&'a str>]) -> BTreeMap<&'a str, Vec<usize>> {
    let mut index: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    //: bug
    // TODO: go through the words of all texts
    //: begin
    for (number, text) in texts.iter().enumerate() {
        for word in text {
            let numbers = index.entry(word).or_default();
            if numbers.last() != Some(&number) {
                numbers.push(number);
            }
        }
    }
    //: end
    index
}
