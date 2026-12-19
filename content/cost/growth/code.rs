/// Returns the cost of a program with these numbers of steps for n and for 2n elements.
fn growth(steps: u64, doubled: u64) -> &'static str {
    //: begin
    if doubled == steps {
        "O(1)"
    } else if 2 * doubled < 3 * steps {
        "O(log n)"
    } else if doubled < 3 * steps {
        "O(n)"
    } else {
        "O(n²)"
    }
    //: end
}
