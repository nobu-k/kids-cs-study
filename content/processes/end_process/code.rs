/// Returns the parents after a process has ended. 1 adopts its children.
fn end_process(parents: &BTreeMap<u32, u32>, process: u32) -> BTreeMap<u32, u32> {
    //: begin
    let mut result = parents.clone();
    result.remove(&process);
    for parent in result.values_mut() {
        if *parent == process {
            *parent = 1;
        }
    }
    result
    //: end
}
