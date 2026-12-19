/// Returns all orders of the items.
fn permutations(items: &[i32]) -> Vec<Vec<i32>> {
    //: begin
    if items.is_empty() {
        return vec![vec![]];
    }
    let mut result = Vec::new();
    for i in 0..items.len() {
        let mut others = items.to_vec();
        let first = others.remove(i);
        for order in permutations(&others) {
            let mut line = vec![first];
            line.extend(order);
            result.push(line);
        }
    }
    result
    //: end
}
