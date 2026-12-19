/// Returns the priorities after all waiting tasks have passed on theirs.
fn inherit(priorities: &[u32], waits_for: &[Option<usize>]) -> Vec<u32> {
    let mut result = priorities.to_vec();
    //: bug
    // TODO: pass the priorities on to those who have the locks
    //: begin
    for _ in priorities {
        for (task, holder) in waits_for.iter().enumerate() {
            if let Some(holder) = *holder {
                result[holder] = result[holder].max(result[task]);
            }
        }
    }
    //: end
    result
}
