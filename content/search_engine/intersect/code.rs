/// Returns the numbers that are in both sorted lists.
fn intersect(first: &[usize], second: &[usize]) -> Vec<usize> {
    let mut both = Vec::new();
    let (mut i, mut j) = (0, 0);
    while i < first.len() && j < second.len() {
        //: bug
        // TODO: compare first[i] and second[j], and move on
        break;
        //: begin
        if first[i] == second[j] {
            both.push(first[i]);
            i += 1;
            j += 1;
        } else if first[i] < second[j] {
            i += 1;
        } else {
            j += 1;
        }
        //: end
    }
    both
}
