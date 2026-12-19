/// Returns whether the name fits the pattern, with at most one star.
fn fits(pattern: &str, name: &str) -> bool {
    //: begin
    let Some((start, end)) = pattern.split_once('*') else {
        return name == pattern;
    };
    let long_enough = name.len() >= start.len() + end.len();
    long_enough && name.starts_with(start) && name.ends_with(end)
    //: end
}
