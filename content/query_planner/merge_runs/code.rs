/// Merges sorted runs into one sorted list.
fn merge_runs(runs: &[Vec<i64>]) -> Vec<i64> {
    let mut merged = Vec::new();
    let mut fronts = vec![0; runs.len()];
    //: bug
    // TODO: append the smallest front, again and again
    fronts.push(0);
    //: begin
    let is_open = |fronts: &[usize], r: usize| fronts[r] < runs[r].len();
    while let Some(best) = (0..runs.len())
        .filter(|&r| is_open(&fronts, r))
        .min_by_key(|&r| runs[r][fronts[r]])
    {
        merged.push(runs[best][fronts[best]]);
        fronts[best] += 1;
    }
    //: end
    merged
}
