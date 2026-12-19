/// Returns the parts, with each pair of `first` and `second` joined.
fn merge_pair(parts: &[String], first: &str, second: &str) -> Vec<String> {
    //: begin
    let mut result = Vec::new();
    let mut i = 0;
    while i < parts.len() {
        if parts[i] == first && parts.get(i + 1).is_some_and(|next| next == second) {
            result.push(format!("{first}{second}"));
            i += 2;
        } else {
            result.push(parts[i].clone());
            i += 1;
        }
    }
    result
    //: end
}
