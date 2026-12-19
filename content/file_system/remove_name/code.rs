/// Returns the counts after a name is gone. Files without names disappear.
fn remove_name(counts: &BTreeMap<u32, u32>, file: u32) -> BTreeMap<u32, u32> {
    let mut counts = counts.clone();
    //: bug
    // TODO: write your code here
    //: begin
    *counts.get_mut(&file).unwrap() -= 1;
    if counts[&file] == 0 {
        counts.remove(&file);
    }
    //: end
    counts
}
