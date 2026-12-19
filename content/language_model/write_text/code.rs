/// Returns a text that begins with `word`, with one more word for each number.
fn write_text<'a>(counts: &Counts<'a>, word: &'a str, numbers: &[usize]) -> String {
    let mut text = vec![word];
    for number in numbers {
        let last = text[text.len() - 1];
        //: bug
        // TODO: append one of the followers of the last word
        //: begin
        let followers: Vec<(&str, usize)> = counts[last]
            .iter()
            .map(|(word, count)| (*word, *count))
            .collect();
        let total: usize = followers.iter().map(|(_, count)| count).sum();
        text.push(choose(&followers, number % total));
        //: end
    }
    text.join(" ")
}
