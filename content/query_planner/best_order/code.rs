/// Returns the order in which joining the tables costs the least.
fn best_order(sizes: &[u64], shrink: &[Vec<u64>]) -> Vec<usize> {
    //: begin
    let all = orders(sizes.len()).into_iter();
    all.min_by_key(|order| order_cost(sizes, shrink, order))
        .unwrap()
    //: end
}
