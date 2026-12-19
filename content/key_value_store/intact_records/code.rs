/// Returns the texts of all records before the first damaged one.
fn intact_records<'a>(records: &[&'a str]) -> Vec<&'a str> {
    let mut texts = Vec::new();
    //: bug
    // TODO: check the length of each record
    //: begin
    for record in records {
        let (length, text) = record.split_once(':').unwrap();
        if length.parse() != Ok(text.len()) {
            break;
        }
        texts.push(text);
    }
    //: end
    texts
}
