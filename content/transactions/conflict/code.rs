/// Returns whether the order of the two steps matters.
fn conflict(first: Step, second: Step) -> bool {
    //: begin
    let writes = first.1 == "write" || second.1 == "write";
    first.0 != second.0 && first.2 == second.2 && writes
    //: end
}
