/// Returns the packets: pairs of a number and a part of the text.
fn split_message(text: &str, size: usize) -> Vec<(usize, String)> {
    let characters: Vec<char> = text.chars().collect();
    //: begin
    let parts = characters.chunks(size);
    parts
        .map(|part| part.iter().collect())
        .enumerate()
        .collect()
    //: end
}
