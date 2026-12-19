/// Returns whether the arrows between the transactions contain no circle.
fn is_serializable(pairs: &[(u32, u32)]) -> bool {
    let mut pairs = pairs.to_vec();
    while !pairs.is_empty() {
        //: bug
        return false;
        //: begin
        let later: BTreeSet<u32> = pairs.iter().map(|&(_, b)| b).collect();
        let before = pairs.len();
        pairs.retain(|(a, _)| later.contains(a));
        if pairs.len() == before {
            return false;
        }
        //: end
    }
    true
}
