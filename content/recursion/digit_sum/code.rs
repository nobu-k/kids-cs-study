/// Returns the sum of the digits of n.
fn digit_sum(n: u64) -> u64 {
    //: begin
    if n < 10 {
        return n;
    }
    digit_sum(n / 10) + n % 10
    //: end
}
