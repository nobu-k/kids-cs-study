/// Returns how many times faster the program is with this many workers.
fn speedup(serial: f64, parallel: f64, workers: usize) -> f64 {
    //: begin
    (serial + parallel) / (serial + parallel / workers as f64)
    //: end
}
