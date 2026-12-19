/// Returns the process and all processes that were started below it.
fn descendants(parents: &BTreeMap<u32, u32>, process: u32) -> Vec<u32> {
    let mut family = vec![process];
    //: bug
    // TODO: write your code here
    //: begin
    for (child, parent) in parents {
        if family.contains(parent) {
            family.push(*child);
        }
    }
    //: end
    family
}
