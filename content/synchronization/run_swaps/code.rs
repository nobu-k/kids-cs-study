/// Returns the counter, and how many swaps have failed.
fn run_swaps(turns: &[u32]) -> (u32, u32) {
    let mut counter = 0;
    let mut failures = 0;
    let mut seen: BTreeMap<u32, u32> = BTreeMap::new();
    //: bug
    // TODO: write your code here
    //: begin
    for thread in turns {
        match seen.remove(thread) {
            None => {
                seen.insert(*thread, counter);
            }
            Some(value) if value == counter => counter += 1,
            Some(_) => failures += 1,
        }
    }
    //: end
    (counter, failures)
}
