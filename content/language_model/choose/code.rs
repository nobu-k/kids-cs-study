/// Returns the word at this place. The followers are pairs of a word and its count.
fn choose<'a>(followers: &[(&'a str, usize)], mut number: usize) -> &'a str {
    //: begin
    for &(word, count) in followers {
        if number < count {
            return word;
        }
        number -= count;
    }
    unreachable!("the number is less than the sum of all counts")
    //: end
}
