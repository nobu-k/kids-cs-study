/// Returns base to the power of exponent.
fn power(base: u64, exponent: u32) -> u64 {
    //: begin
    if exponent == 0 {
        return 1;
    }
    let half = power(base, exponent / 2);
    if exponent % 2 == 1 {
        half * half * base
    } else {
        half * half
    }
    //: end
}
