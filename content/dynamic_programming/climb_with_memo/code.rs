/// Returns in how many ways you can climb `steps` steps, taking one or two at a time.
/// `memo` has the answers that are known already, with the number of steps as the key.
fn climb_with_memo(steps: usize, memo: &mut HashMap<usize, u64>) -> u64 {
    if steps < 2 {
        return 1;
    }
    //: bug
    // TODO: use the memo. Everything else is right already.
    climb_with_memo(steps - 1, memo) + climb_with_memo(steps - 2, memo)
    //: begin
    if let Some(&ways) = memo.get(&steps) {
        return ways;
    }
    let ways = climb_with_memo(steps - 1, memo) + climb_with_memo(steps - 2, memo);
    memo.insert(steps, ways);
    ways
    //: end
}
