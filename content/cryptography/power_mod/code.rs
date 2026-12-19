/// Returns the remainder of base^exponent divided by modulus, which is less than 2^32.
fn power_mod(mut base: u64, mut exponent: u64, modulus: u64) -> u64 {
    //: begin
    let mut result = 1;
    while exponent > 0 {
        if exponent % 2 == 1 {
            result = result * base % modulus;
        }
        base = base * base % modulus;
        exponent /= 2;
    }
    result
    //: end
}
