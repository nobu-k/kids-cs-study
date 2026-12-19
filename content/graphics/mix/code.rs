/// Returns the number that is `part` of the way from `first` to `second`.
fn mix(first: f64, second: f64, part: f64) -> f64 {
    //: begin
    first + (second - first) * part
    //: end
}
