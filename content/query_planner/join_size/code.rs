/// Estimates the rows of a join from the rows and different values of both sides.
fn join_size(left: u64, right: u64, left_values: u64, right_values: u64) -> u64 {
    //: begin
    left * right / left_values.max(right_values)
    //: end
}
