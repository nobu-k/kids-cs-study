/// Returns the position of each label.
fn find_labels<'a>(lines: &[&'a str]) -> HashMap<&'a str, usize> {
    //: begin
    let mut labels = HashMap::new();
    let mut position = 0;
    for line in lines {
        if let Some(name) = line.strip_suffix(':') {
            labels.insert(name, position);
        } else {
            position += 1;
        }
    }
    labels
    //: end
}
