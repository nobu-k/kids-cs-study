/// Returns the pairs (a, b): a step of a comes before a conflicting one of b.
fn who_is_first(steps: &[Step]) -> Vec<(u32, u32)> {
    let mut pairs = BTreeSet::new();
    //: bug
    // TODO: compare each step with all later ones
    //: begin
    for (i, &first) in steps.iter().enumerate() {
        for &second in &steps[i + 1..] {
            if conflict(first, second) {
                pairs.insert((first.0, second.0));
            }
        }
    }
    //: end
    pairs.into_iter().collect()
}
