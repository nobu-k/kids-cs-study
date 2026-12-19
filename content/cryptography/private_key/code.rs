const E: u64 = 17;

/// Returns the private number d for the primes p and q.
fn private_key(p: u64, q: u64) -> u64 {
    //: begin
    let m = (p - 1) * (q - 1);
    let mut d = 1;
    while E * d % m != 1 {
        d += 1;
    }
    d
    //: end
}
