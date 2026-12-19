use std::time::Instant;

const COUNT: usize = 20000;

/// Returns how long the method takes for a copy of the numbers.
fn milliseconds(method: fn(&mut Vec<u64>), numbers: &[u64]) -> f64 {
    //: begin
    let mut copy = numbers.to_vec();
    let start = Instant::now();
    method(&mut copy);
    start.elapsed().as_secs_f64() * 1000.0
    //: end
}
