/// Returns the best value of the first `count` items for `capacity`. `memo` has the
/// answers that are known already. The keys are pairs (count, capacity).
fn best_with_memo(
    items: &[(usize, u32)],
    count: usize,
    capacity: usize,
    memo: &mut HashMap<(usize, usize), u32>,
) -> u32 {
    //: begin
    if count == 0 {
        return 0;
    }
    if let Some(&known) = memo.get(&(count, capacity)) {
        return known;
    }
    let (weight, value) = items[count - 1];
    let mut best = best_with_memo(items, count - 1, capacity, memo);
    if weight <= capacity {
        best = best.max(value + best_with_memo(items, count - 1, capacity - weight, memo));
    }
    memo.insert((count, capacity), best);
    best
    //: end
}
