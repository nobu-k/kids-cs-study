/// Returns all ways to choose some of the items.
fn subsets(items: &[i32]) -> Vec<Vec<i32>> {
    //: begin
    let Some((&first, others)) = items.split_first() else {
        return vec![vec![]];
    };
    let mut result = subsets(others);
    for index in 0..result.len() {
        let mut chosen = vec![first];
        chosen.extend(&result[index]);
        result.push(chosen);
    }
    result
    //: end
}
