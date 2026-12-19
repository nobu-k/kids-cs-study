/// Returns how many orders lead to each result.
fn count_results() -> BTreeMap<i32, usize> {
    //: begin
    let mut counts = BTreeMap::new();
    for order in all_orders(3, 3) {
        *counts.entry(run_order(&order)).or_insert(0) += 1;
    }
    counts
    //: end
}
